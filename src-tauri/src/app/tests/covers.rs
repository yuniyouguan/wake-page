use super::*;
use tokio::{sync::oneshot, time::timeout};

/// 只限制需要协调的回调及锁等待，各阶段分别给出超时位置。
async fn wait_for<T>(stage: &str, task: impl Future<Output = T>) -> T {
    timeout(Duration::from_secs(15), task)
        .await
        .unwrap_or_else(|_| panic!("{stage}超时"))
}

/// 用受控的渲染回调覆盖重启、重复提交和失败保留旧图。端口、文件及历史均为真实资源。
#[tokio::test]
async fn stale_capture_cannot_replace_the_current_cover() {
    use crate::runtime::CaptureState;

    let (tmp, library, site) = fixture(true, |_| Ok(())).await;
    drop(library);
    let (tx, jobs) = mpsc::channel(4);
    let app = Library::load(tmp.path(), |_| Ok(()), Some(tx))
        .await
        .unwrap();
    let (submit, mut renders) = mpsc::channel(4);
    let worker = app.process_covers(jobs, |_| async {
        let (reply, data) = oneshot::channel();
        submit.send(reply).await.unwrap();
        data.await.unwrap()
    });
    let complete = async |reply: oneshot::Sender<Option<Vec<u8>>>, image| {
        let mut changes = app.changes.subscribe();
        reply.send(image).unwrap();
        wait_for("等待封面结果通知", async {
            while !matches!(changes.recv().await.unwrap(), Change::Cover) {}
        })
        .await;
    };
    let exercise = async {
        app.control(&site.id, Action::Start).await.unwrap();
        let first = wait_for("首次渲染", renders.recv()).await.unwrap();
        wait_for("渲染期间重启", app.control(&site.id, Action::Restart))
            .await
            .unwrap();
        first.send(Some(vec![1])).unwrap();
        let second = wait_for("重启后渲染", renders.recv()).await.unwrap();
        assert!(!app.covers.exists(&site.id).await);
        complete(second, Some(vec![2])).await;
        assert_eq!(app.read_cover(&site.id).await.unwrap(), vec![2]);

        app.queue_cover(&site.id).unwrap();
        let refresh = wait_for("再次刷新封面", renders.recv()).await.unwrap();
        complete(refresh, Some(vec![3])).await;
        assert_eq!(app.read_cover(&site.id).await.unwrap(), vec![3]);

        app.queue_cover(&site.id).unwrap();
        app.queue_cover(&site.id).unwrap();
        let retry = wait_for("手动刷新", renders.recv()).await.unwrap();
        complete(retry, None).await;
        assert_eq!(
            app.get(&site.id).await.unwrap().live.capture,
            CaptureState::Failed
        );
        assert!(renders.try_recv().is_err());
        assert_eq!(app.read_cover(&site.id).await.unwrap(), vec![3]);
        let log = history::recent(&app.db, &site.id, 20).await.unwrap();
        assert_eq!(log.iter().filter(|e| e.code == "COVER_READY").count(), 2);
        assert_eq!(log.last().unwrap().code, "COVER_FAILED");
        app.remove(&site.id).await.unwrap();
        assert!(app.covers.versions().await.is_empty());
    };
    tokio::select! {
        _ = worker => panic!("封面消费者提前退出"),
        _ = exercise => {},
    }
}

use super::*;

/// 用受控的渲染回调覆盖重启、重复提交和失败保留旧图。端口、文件及历史均为真实资源。
#[tokio::test]
async fn stale_capture_cannot_replace_the_current_cover() {
    use crate::runtime::CaptureState;
    use tokio::{sync::oneshot, time::timeout};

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
    let exercise = async {
        app.control(&site.id, Action::Start).await.unwrap();
        let first = renders.recv().await.unwrap();
        app.control(&site.id, Action::Restart).await.unwrap();
        first.send(Some(vec![1])).unwrap();
        let second = renders.recv().await.unwrap();
        assert!(!app.covers.exists(&site.id).await);
        let mut changes = app.changes.subscribe();
        second.send(Some(vec![2])).unwrap();
        while !matches!(changes.recv().await.unwrap(), Change::Cover) {}
        assert_eq!(app.read_cover(&site.id).await.unwrap(), vec![2]);

        app.queue_cover(&site.id).unwrap();
        app.queue_cover(&site.id).unwrap();
        let retry = renders.recv().await.unwrap();
        let mut changes = app.changes.subscribe();
        retry.send(None).unwrap();
        while !matches!(changes.recv().await.unwrap(), Change::Cover) {}
        assert_eq!(
            app.get(&site.id).await.unwrap().live.capture,
            CaptureState::Failed
        );
        assert!(renders.try_recv().is_err());
        assert_eq!(app.read_cover(&site.id).await.unwrap(), vec![2]);
        let log = history::recent(&app.db, &site.id, 20).await.unwrap();
        assert_eq!(log.iter().filter(|e| e.code == "COVER_READY").count(), 1);
        assert_eq!(log.last().unwrap().code, "COVER_FAILED");
        app.remove(&site.id).await.unwrap();
        assert!(app.covers.versions().await.is_empty());
    };
    tokio::select! {
        _ = worker => panic!("封面消费者提前退出"),
        result = timeout(Duration::from_secs(6), exercise) => result.unwrap(),
    }
}

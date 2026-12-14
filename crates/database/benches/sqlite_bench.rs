#![allow(clippy::unwrap_used, clippy::expect_used)]

use criterion::{criterion_group, criterion_main, Criterion};
use djcs_database::SqliteDatabase;
use djcs_domain::{ThemeId, Timestamp};
use djcs_projects::{Project, ProjectRepository};
use djcs_templates::TemplateId;
use tempfile::TempDir;

fn bench_list_projects(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let tmp = TempDir::new().unwrap();
    let db_path = tmp.path().join("bench.sqlite3");

    let db = rt.block_on(async {
        let db = SqliteDatabase::open(&db_path).await.unwrap();
        let now = Timestamp::now();
        for i in 0..100 {
            let proj = Project::create(
                &format!("Set #{i}"),
                ThemeId::default(),
                TemplateId::Transition,
                now,
            )
            .unwrap();
            db.save_project(&proj).await.unwrap();
        }
        db
    });

    c.bench_function("sqlite_list_100_projects", |b| {
        b.to_async(&rt).iter(|| async {
            let items = db.list_projects().await.unwrap();
            assert_eq!(items.len(), 100);
        });
    });
}

criterion_group!(benches, bench_list_projects);
criterion_main!(benches);

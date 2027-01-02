//! What a write must not lose or break: fields FHIR cannot carry, and a merge too big to be saved again.
//!
//! `#[ignore]`d: boots the app against Postgres.

use axa_test::prelude::*;
use care_pathway_matcher::CarePathway;
use care_pathway_service::app::App;
use care_pathway_service::models::care_pathways::Model;
use serde_json::{Value, json};
use serial_test::serial;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn a_merge_that_would_make_a_record_too_big_to_edit_is_refused() {
    request::<App, _, _>(|request, ctx| async move {
        let with = |name: &str, prefix: &str| {
            let mut p = CarePathway::new(name);
            p.keywords = (0..150).map(|i| format!("{prefix}{i}")).collect();
            p
        };
        let main = Model::create(&ctx.db, &with("Wide", "a"))
            .await
            .expect("create");
        let dup = Model::create(&ctx.db, &with("Broad", "b"))
            .await
            .expect("create");
        let refused = request
            .post("/api/care-pathways/merge")
            .json(&json!({"main_pid": main.pid, "duplicate_pid": dup.pid}))
            .await;
        assert_eq!(refused.status_code(), 422, "{}", refused.text());
        assert!(refused.text().contains("keywords"), "{}", refused.text());
        let still = request
            .get(&format!("/api/care-pathways/{}", dup.pid))
            .await;
        assert_eq!(still.status_code(), 200, "nothing was written");
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (DB_URL)"]
async fn a_fhir_update_keeps_what_fhir_cannot_carry() {
    request::<App, _, _>(|request, ctx| async move {
        let mut p = CarePathway::new("Stroke");
        p.tags = vec!["review".into()];
        p.relationships = vec![care_pathway_matcher::RelationshipRef {
            relation: care_pathway_matcher::RelationKind::Supersedes,
            pathway_id: "11111111-1111-1111-1111-111111111111".into(),
        }];
        let made = Model::create(&ctx.db, &p).await.expect("create");
        let mut resource: Value = request
            .get(&format!("/fhir/PlanDefinition/{}", made.pid))
            .await
            .json();
        resource["title"] = json!("Stroke, revised");
        let put = request
            .put(&format!("/fhir/PlanDefinition/{}", made.pid))
            .json(&resource)
            .await;
        assert_eq!(put.status_code(), 200, "{}", put.text());
        let now: Value = request
            .get(&format!("/api/care-pathways/{}", made.pid))
            .await
            .json();
        assert_eq!(now["tags"], json!(["review"]), "{now}");
        assert_eq!(
            now["relationships"].as_array().map(Vec::len),
            Some(1),
            "{now}"
        );
    })
    .await;
}

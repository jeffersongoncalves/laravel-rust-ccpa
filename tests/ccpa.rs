use laravel::config::Env;
use laravel::db::{self, values};
use laravel::testing::prelude::*;
use laravel_rust_ccpa::{
    CcpaField, CcpaServiceProvider, DataCategory, Field, ModelSpec, PiCategory, Strategy, privacy,
};

fn app(hash_key: &'static str) -> Application {
    Application::configure()
        .replace_env(Env::from_iter([
            ("APP_ENV", "testing"),
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("SESSION_DRIVER", "memory"),
            ("DB_CONNECTION", "primary"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("CCPA_HASH_KEY", hash_key),
        ]))
        .with_providers(|providers| {
            providers.add(
                CcpaServiceProvider::new().model(
                    ModelSpec::new("Customer", "customers")
                        .field(
                            Field::new("email")
                                .anonymize(Strategy::Hash)
                                .category(DataCategory::Personal)
                                .pi_category(PiCategory::Identifiers)
                                .purpose("billing")
                                .shared(),
                        )
                        .field(
                            Field::new("location")
                                .category(DataCategory::Sensitive)
                                .pi_category(PiCategory::Geolocation)
                                .sold(),
                        ),
                ),
            );
        })
        .refresh_database()
        .create()
}

#[test]
fn pi_categories_round_trip() {
    for category in PiCategory::ALL {
        assert_eq!(PiCategory::parse(category.as_str()), Some(category));
    }
    assert_eq!(PiCategory::parse("whatever"), None);
    assert_eq!(DataCategory::Sensitive.as_str(), "sensitive");
}

#[tokio::test]
async fn declares_ccpa_details_and_hashes_with_the_ccpa_key() {
    app("ccpa-secret")
        .scope(async || {
            let rows = privacy::inventory();
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0]["category"], "personal");
            assert_eq!(rows[0]["pi_category"], "identifiers");
            assert_eq!(rows[0]["purpose"], "billing");
            assert_eq!(rows[0]["shared"], "true");
            assert_eq!(rows[1]["category"], "sensitive");
            assert_eq!(rows[1]["sold"], "true");
            assert_eq!(
                laravel::config::config()
                    .section::<privacy::PrivacyConfig>()
                    .hash_key,
                "ccpa-secret"
            );

            db::default_connection()?
                .schema()
                .create("customers", |table| {
                    table.id();
                    table.string("email").nullable();
                    table.text("location").nullable();
                    table.timestamps();
                })
                .await?;
            db::table("customers")
                .insert(values! { email: "ann@example.com", location: Some("37.77,-122.41") })
                .await?;
            let erased = privacy::anonymize("Customer", 1_i64).await?;
            assert_eq!(erased, ["email", "location"]);
            let row = privacy::export("Customer", 1_i64).await?.unwrap();
            let expected =
                privacy::Strategy::Hash.apply(&serde_json::json!("ann@example.com"), "ccpa-secret");
            assert_eq!(row["email"], expected);
            assert!(row["location"].is_null());
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

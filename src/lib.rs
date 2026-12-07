//! CCPA/CPRA (California Consumer Privacy Act) core for Laravel for Rust, on the
//! [`laravel_rust_privacy`] engine: personal and sensitive personal information, the statutory
//! categories of personal information, and whether a column is sold or shared, typed on each
//! column; plus a provider that keys hashing with `CCPA_HASH_KEY`.
//!
//! Inventory, export, anonymization, retention, the audit log, the consent ledger and
//! k-anonymity are the engine's: use them through [`privacy`].

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

pub use laravel_rust_privacy as privacy;
pub use laravel_rust_privacy::{Field, ModelSpec, Strategy};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DataCategory {
    /// Personal information (Cal. Civ. Code §1798.140(v)).
    Personal,
    /// Sensitive personal information (§1798.140(ae)): government identifiers, account log-in
    /// with credentials, financial account with access codes, precise geolocation, racial or
    /// ethnic origin, religion, union membership, private communications, genetic, biometric,
    /// health, sex life or orientation.
    Sensitive,
}

impl DataCategory {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Personal => "personal",
            Self::Sensitive => "sensitive",
        }
    }
}

/// Categories of personal information (§1798.140(v)(1)(A)-(K)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PiCategory {
    /// (A) name, alias, email, IP, account name, SSN...
    Identifiers,
    /// (B) §1798.80(e): signature, address, phone, bank...
    CustomerRecords,
    /// (C) characteristics protected under California or federal law.
    ProtectedClassifications,
    /// (D) purchase history and tendencies.
    Commercial,
    /// (E)
    Biometric,
    /// (F) browsing, search, interactions.
    InternetActivity,
    /// (G)
    Geolocation,
    /// (H) audio, electronic, visual, thermal, olfactory.
    Sensory,
    /// (I) employment-related information.
    Professional,
    /// (J) non-public education information.
    Education,
    /// (K) profiles drawn from the above.
    Inferences,
}

impl PiCategory {
    pub const ALL: [Self; 11] = [
        Self::Identifiers,
        Self::CustomerRecords,
        Self::ProtectedClassifications,
        Self::Commercial,
        Self::Biometric,
        Self::InternetActivity,
        Self::Geolocation,
        Self::Sensory,
        Self::Professional,
        Self::Education,
        Self::Inferences,
    ];

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Identifiers => "identifiers",
            Self::CustomerRecords => "customer_records",
            Self::ProtectedClassifications => "protected_classifications",
            Self::Commercial => "commercial",
            Self::Biometric => "biometric",
            Self::InternetActivity => "internet_activity",
            Self::Geolocation => "geolocation",
            Self::Sensory => "sensory",
            Self::Professional => "professional",
            Self::Education => "education",
            Self::Inferences => "inferences",
        }
    }

    /// The category named `value` (as [`as_str`](Self::as_str) writes it).
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.as_str() == value)
    }
}

/// CCPA details on a privacy [`Field`]: they show in the inventory (`privacy:inventory`).
pub trait CcpaField {
    /// `category`: personal (default when unset) or sensitive.
    #[must_use]
    fn category(self, category: DataCategory) -> Self;
    /// `pi_category`: the statutory category, for the notice at collection.
    #[must_use]
    fn pi_category(self, category: PiCategory) -> Self;
    /// `purpose`: the business or commercial purpose.
    #[must_use]
    fn purpose(self, purpose: &str) -> Self;
    /// `sold`: true, the column is sold (§1798.140(ad)).
    #[must_use]
    fn sold(self) -> Self;
    /// `shared`: true, the column is shared for cross-context behavioral advertising
    /// (§1798.140(ah)).
    #[must_use]
    fn shared(self) -> Self;
}

impl CcpaField for Field {
    fn category(self, category: DataCategory) -> Self {
        self.detail("category", category.as_str())
    }

    fn pi_category(self, category: PiCategory) -> Self {
        self.detail("pi_category", category.as_str())
    }

    fn purpose(self, purpose: &str) -> Self {
        self.detail("purpose", purpose)
    }

    fn sold(self) -> Self {
        self.detail("sold", "true")
    }

    fn shared(self) -> Self {
        self.detail("shared", "true")
    }
}

/// The privacy engine's provider, with the hash key from `CCPA_HASH_KEY` (then
/// `PRIVACY_HASH_KEY`, then `APP_KEY`). Register it instead of `PrivacyServiceProvider`.
#[derive(Debug, Clone, Default)]
pub struct CcpaServiceProvider {
    privacy: privacy::PrivacyServiceProvider,
}

impl CcpaServiceProvider {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn model(mut self, model: ModelSpec) -> Self {
        self.privacy = self.privacy.model(model);
        self
    }

    /// A consent purpose, as on `PrivacyServiceProvider`.
    #[must_use]
    pub fn purpose(mut self, name: impl Into<String>, purpose: privacy::Purpose) -> Self {
        self.privacy = self.privacy.purpose(name, purpose);
        self
    }
}

impl ServiceProvider for CcpaServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        self.privacy.config(config, env);
        if let Some(key) = env
            .get::<String>("CCPA_HASH_KEY")
            .filter(|key| !key.is_empty())
        {
            let mut privacy = config.section::<privacy::PrivacyConfig>().clone();
            privacy.hash_key = key;
            config.set(privacy);
        }
    }

    fn register(&self, app: &mut Registrar) {
        self.privacy.register(app);
    }
}

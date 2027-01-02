use std::sync::Arc;

use crate::config::app_config::AppConfig;
use crate::config::test_config::test_config;
use crate::repositories::api_keys_repository::MockIApiKeyRepository;
use crate::repositories::audit_logs_repository::MockIAuditLogRepository;
use crate::repositories::capital_shares_repository::MockICapitalShareRepository;
use crate::repositories::categories_repository::MockICategoryRepository;
use crate::repositories::container::AppContainer;
use crate::repositories::credit_ledgers_repository::MockICreditLedgerRepository;
use crate::repositories::financial_entries_repository::MockIFinancialEntryRepository;
use crate::repositories::kyc_documents_repository::MockIKycDocumentRepository;
use crate::repositories::kyc_verifications_repository::MockIKycVerificationRepository;
use crate::repositories::magic_link_token_repository::MockIMagicLinkTokenRepository;
use crate::repositories::members_repository::MockIMemberRepository;
use crate::repositories::membership_requests_repository::MockIMembershipRequestRepository;
use crate::repositories::notifications_repository::MockINotificationRepository;
use crate::repositories::oauth_identities_repository::MockIOAuthIdentityRepository;
use crate::repositories::order_items_repository::MockIOrderItemRepository;
use crate::repositories::orders_repository::MockIOrderRepository;
use crate::repositories::payments_repository::MockIPaymentRepository;
use crate::repositories::permissions_repository::MockIPermissionRepository;
use crate::repositories::products_repository::MockIProductRepository;
use crate::repositories::profiles_repository::MockIProfileRepository;
use crate::repositories::purchase_request_items_repository::MockIPurchaseRequestItemRepository;
use crate::repositories::purchase_requests_repository::MockIPurchaseRequestRepository;
use crate::repositories::push_devices_repository::MockIPushDeviceRepository;
use crate::repositories::refresh_tokens_repository::MockIRefreshTokenRepository;
use crate::repositories::roles_repository::MockIRoleRepository;
use crate::repositories::stock_movements_repository::MockIStockMovementRepository;
use crate::repositories::supplier_quote_items_repository::MockISupplierQuoteItemRepository;
use crate::repositories::supplier_quotes_repository::MockISupplierQuoteRepository;
use crate::repositories::supplier_users_repository::MockISupplierUserRepository;
use crate::repositories::suppliers_repository::MockISupplierRepository;
use crate::repositories::surplus_distributions_repository::MockISurplusDistributionRepository;
use crate::repositories::surpluses_repository::MockISurplusRepository;
use crate::repositories::units_repository::MockIUnitRepository;
use crate::repositories::user_roles_repository::MockIUserRoleRepository;
use crate::repositories::users_repository::MockIUserRepository;
use crate::services::cache_service::CacheManager;

/// Build a deterministic test `AppConfig` (shared with other modules).
pub fn mock_app_config() -> AppConfig {
    test_config()
}

/// A confirmed, unlocked user with a protected email, for handler tests.
pub fn mock_user(email: &str) -> crate::models::user::User {
    use time::OffsetDateTime;
    use uuid::Uuid;

    let security = crate::security::SecurityService::from_config(&mock_app_config()).unwrap();
    let protected_email = security.protect_email(email).unwrap();

    let now = OffsetDateTime::now_utc();
    crate::models::user::User {
        id: Uuid::new_v4(),
        email_blind_index: protected_email.blind_index,
        email_encrypted: protected_email.encrypted,
        encrypted_password: crate::services::auth_service::password::hash_password(
            "CorrectPassword1",
            &mock_app_config(),
        )
        .unwrap(),
        reset_password_token_digest: None,
        reset_password_sent_at: None,
        remember_created_at: None,
        sign_in_count: 0,
        current_sign_in_at: None,
        last_sign_in_at: None,
        current_sign_in_ip: None,
        last_sign_in_ip: None,
        confirmation_token_digest: None,
        confirmed_at: Some(now),
        confirmation_sent_at: None,
        unconfirmed_email_blind_index: None,
        unconfirmed_email_encrypted: None,
        failed_attempts: 0,
        unlock_token_digest: None,
        locked_at: None,
        otp_secret: None,
        otp_enabled_at: None,
        otp_backup_codes: None,
        otp_key_version: 1,
        encryption_key_version: 1,
        created_at: now,
        updated_at: now,
    }
}

pub fn mock_container() -> AppContainer {
    let redis_cfg = deadpool_redis::Config::from_url("redis://127.0.0.1:6379");
    let pool = redis_cfg
        .create_pool(Some(deadpool_redis::Runtime::Tokio1))
        .unwrap();

    let cache = Arc::new(CacheManager::from_pool(
        pool.clone(),
        std::time::Duration::from_secs(60),
    ));

    let config = test_config();
    let email_service = Arc::new(crate::services::email_service::EmailService::new(&config));
    // The mock container never calls order_service in handler unit tests; the
    // pool is lazy and only connects if a test actually invokes it.
    let order_database = crate::db::database::Database::from_config(&config);
    let order_service = Arc::new(crate::services::order_service::OrderService::new(
        order_database.pool,
        crate::services::pix_brcode::PixSettings::from_config(&config),
    ));
    // The mock container never calls surplus_service in handler unit tests; the
    // pool is lazy and only connects if a test actually invokes it.
    let surplus_service = Arc::new(crate::services::surplus_service::SurplusService::new(
        crate::db::database::Database::from_config(&config).pool,
    ));
    // The mock container never calls dashboard_analytics in handler unit
    // tests; the pool is lazy and only connects if a test invokes it.
    let dashboard_analytics = Arc::new(
        crate::services::dashboard_analytics_service::DashboardAnalyticsService::new(
            crate::db::database::Database::from_config(&config).pool,
        ),
    );
    // The mock container never calls inventory in handler unit tests; the
    // pool is lazy and only connects if a test invokes it.
    let inventory = Arc::new(crate::services::inventory_service::InventoryService::new(
        crate::db::database::Database::from_config(&config).pool,
    ));
    // The mock container never calls supplier_quote_service in handler unit
    // tests; the pool is lazy and only connects if a test invokes it.
    let supplier_quote_service = Arc::new(
        crate::services::supplier_quote_service::SupplierQuoteService::new(
            crate::db::database::Database::from_config(&config).pool,
        ),
    );
    let purchase_request_service = Arc::new(
        crate::services::purchase_request_service::PurchaseRequestService::new(
            crate::db::database::Database::from_config(&config).pool,
        ),
    );

    let users_repo = Arc::new(MockIUserRepository::new());

    // Database-backed API keys resolve to nothing in handler tests unless
    // a test installs its own expectations on the container field.
    let mut api_keys_mock = MockIApiKeyRepository::new();
    api_keys_mock
        .expect_find_valid_by_digest()
        .returning(|_| Ok(None));
    api_keys_mock.expect_touch_last_used().returning(|_| Ok(1));

    AppContainer {
        config: Arc::new(config),
        cache,
        users: users_repo.clone(),
        profiles: Arc::new(MockIProfileRepository::new()),
        refresh_tokens: Arc::new(MockIRefreshTokenRepository::new()),
        user_roles: Arc::new(MockIUserRoleRepository::new()),
        roles: Arc::new(MockIRoleRepository::new()),
        permissions: Arc::new(MockIPermissionRepository::new()),
        domain_audit_logs: Arc::new(MockIAuditLogRepository::new()),
        magic_link_tokens: Arc::new(MockIMagicLinkTokenRepository::new()),
        api_keys: Arc::new(api_keys_mock),
        units: Arc::new(MockIUnitRepository::new()),
        members: Arc::new(MockIMemberRepository::new()),
        membership_requests: Arc::new(MockIMembershipRequestRepository::new()),
        capital_shares: Arc::new(MockICapitalShareRepository::new()),
        categories: Arc::new(MockICategoryRepository::new()),
        suppliers: Arc::new(MockISupplierRepository::new()),
        supplier_users: Arc::new(MockISupplierUserRepository::new()),
        products: Arc::new(MockIProductRepository::new()),
        orders: Arc::new(MockIOrderRepository::new()),
        order_items: Arc::new(MockIOrderItemRepository::new()),
        payments: Arc::new(MockIPaymentRepository::new()),
        purchase_requests: Arc::new(MockIPurchaseRequestRepository::new()),
        purchase_request_items: Arc::new(MockIPurchaseRequestItemRepository::new()),
        supplier_quotes: Arc::new(MockISupplierQuoteRepository::new()),
        supplier_quote_items: Arc::new(MockISupplierQuoteItemRepository::new()),
        kyc_verifications: Arc::new(MockIKycVerificationRepository::new()),
        kyc_documents: Arc::new(MockIKycDocumentRepository::new()),
        credit_ledgers: Arc::new(MockICreditLedgerRepository::new()),
        financial_entries: Arc::new(MockIFinancialEntryRepository::new()),
        surpluses: Arc::new(MockISurplusRepository::new()),
        surplus_distributions: Arc::new(MockISurplusDistributionRepository::new()),
        stock_movements: Arc::new(MockIStockMovementRepository::new()),
        notifications: Arc::new(MockINotificationRepository::new()),
        push_devices: Arc::new(MockIPushDeviceRepository::new()),
        oauth_identities: Arc::new(MockIOAuthIdentityRepository::new()),
        access_token_blacklist: Arc::new(
            crate::repositories::access_token_blacklist::AccessTokenBlacklist::new(pool),
        ),
        email_service,
        order_service,
        surplus_service,
        dashboard_analytics,
        inventory,
        supplier_quote_service,
        purchase_request_service,
    }
}

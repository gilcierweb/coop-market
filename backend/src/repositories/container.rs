#![allow(dead_code)]

use std::sync::Arc;

use crate::config::app_config::AppConfig;
use crate::db::database::DBPool;
use crate::repositories::access_token_blacklist::AccessTokenBlacklist;
use crate::repositories::api_keys_repository::{ApiKeysRepository, IApiKeyRepository};
use crate::repositories::audit_logs_repository::{AuditLogsRepository, IAuditLogRepository};
use crate::repositories::capital_shares_repository::{
    CapitalSharesRepository, ICapitalShareRepository,
};
use crate::repositories::categories_repository::{CategoriesRepository, ICategoryRepository};
use crate::repositories::credit_ledgers_repository::{
    CreditLedgersRepository, ICreditLedgerRepository,
};
use crate::repositories::financial_entries_repository::{
    FinancialEntriesRepository, IFinancialEntryRepository,
};
use crate::repositories::kyc_documents_repository::{
    IKycDocumentRepository, KycDocumentsRepository,
};
use crate::repositories::kyc_verifications_repository::{
    IKycVerificationRepository, KycVerificationsRepository,
};
use crate::repositories::magic_link_token_repository::{
    IMagicLinkTokenRepository, MagicLinkTokenRepository,
};
use crate::repositories::members_repository::{IMemberRepository, MembersRepository};
use crate::repositories::membership_requests_repository::{
    IMembershipRequestRepository, MembershipRequestsRepository,
};
use crate::repositories::notifications_repository::{
    INotificationRepository, NotificationsRepository,
};
use crate::repositories::oauth_identities_repository::{
    IOAuthIdentityRepository, OAuthIdentitiesRepository,
};
use crate::repositories::order_items_repository::{IOrderItemRepository, OrderItemsRepository};
use crate::repositories::orders_repository::{IOrderRepository, OrdersRepository};
use crate::repositories::payments_repository::{IPaymentRepository, PaymentsRepository};
use crate::repositories::permissions_repository::{IPermissionRepository, PermissionsRepository};
use crate::repositories::products_repository::{IProductRepository, ProductsRepository};
use crate::repositories::profiles_repository::{IProfileRepository, ProfilesRepository};
use crate::repositories::purchase_request_items_repository::{
    IPurchaseRequestItemRepository, PurchaseRequestItemsRepository,
};
use crate::repositories::purchase_requests_repository::{
    IPurchaseRequestRepository, PurchaseRequestsRepository,
};
use crate::repositories::push_devices_repository::{IPushDeviceRepository, PushDevicesRepository};
use crate::repositories::refresh_tokens_repository::{
    IRefreshTokenRepository, RefreshTokensRepository,
};
use crate::repositories::roles_repository::{IRoleRepository, RolesRepository};
use crate::repositories::stock_movements_repository::{
    IStockMovementRepository, StockMovementsRepository,
};
use crate::repositories::supplier_quote_items_repository::{
    ISupplierQuoteItemRepository, SupplierQuoteItemsRepository,
};
use crate::repositories::supplier_quotes_repository::{
    ISupplierQuoteRepository, SupplierQuotesRepository,
};
use crate::repositories::supplier_users_repository::{
    ISupplierUserRepository, SupplierUsersRepository,
};
use crate::repositories::suppliers_repository::{ISupplierRepository, SuppliersRepository};
use crate::repositories::surplus_distributions_repository::{
    ISurplusDistributionRepository, SurplusDistributionsRepository,
};
use crate::repositories::surpluses_repository::{ISurplusRepository, SurplusesRepository};
use crate::repositories::units_repository::{IUnitRepository, UnitsRepository};
use crate::repositories::user_roles_repository::{IUserRoleRepository, UserRolesRepository};
use crate::repositories::users_repository::{IUserRepository, UsersRepository};
use crate::services::dashboard_analytics_service::DashboardAnalyticsService;
use crate::services::email_service::EmailService;
use crate::services::inventory_service::InventoryService;
use crate::services::order_service::OrderService;
use crate::services::pix_brcode::PixSettings;
use crate::services::purchase_request_service::PurchaseRequestService;
use crate::services::supplier_quote_service::SupplierQuoteService;
use crate::services::surplus_service::SurplusService;

pub struct AppContainer {
    pub config: Arc<AppConfig>,
    pub cache: Arc<crate::services::cache_service::CacheManager>,
    pub users: Arc<dyn IUserRepository>,
    pub profiles: Arc<dyn IProfileRepository>,
    pub refresh_tokens: Arc<dyn IRefreshTokenRepository>,
    pub user_roles: Arc<dyn IUserRoleRepository>,
    pub roles: Arc<dyn IRoleRepository>,
    pub permissions: Arc<dyn IPermissionRepository>,
    pub domain_audit_logs: Arc<dyn IAuditLogRepository>,
    pub magic_link_tokens: Arc<dyn IMagicLinkTokenRepository>,
    pub api_keys: Arc<dyn IApiKeyRepository>,
    pub units: Arc<dyn IUnitRepository>,
    pub members: Arc<dyn IMemberRepository>,
    pub membership_requests: Arc<dyn IMembershipRequestRepository>,
    pub capital_shares: Arc<dyn ICapitalShareRepository>,
    pub categories: Arc<dyn ICategoryRepository>,
    pub suppliers: Arc<dyn ISupplierRepository>,
    pub supplier_users: Arc<dyn ISupplierUserRepository>,
    pub products: Arc<dyn IProductRepository>,
    pub orders: Arc<dyn IOrderRepository>,
    pub order_items: Arc<dyn IOrderItemRepository>,
    pub payments: Arc<dyn IPaymentRepository>,
    pub purchase_requests: Arc<dyn IPurchaseRequestRepository>,
    pub purchase_request_items: Arc<dyn IPurchaseRequestItemRepository>,
    pub supplier_quotes: Arc<dyn ISupplierQuoteRepository>,
    pub supplier_quote_items: Arc<dyn ISupplierQuoteItemRepository>,
    pub kyc_verifications: Arc<dyn IKycVerificationRepository>,
    pub kyc_documents: Arc<dyn IKycDocumentRepository>,
    pub credit_ledgers: Arc<dyn ICreditLedgerRepository>,
    pub financial_entries: Arc<dyn IFinancialEntryRepository>,
    pub surpluses: Arc<dyn ISurplusRepository>,
    pub surplus_distributions: Arc<dyn ISurplusDistributionRepository>,
    pub stock_movements: Arc<dyn IStockMovementRepository>,
    pub notifications: Arc<dyn INotificationRepository>,
    pub push_devices: Arc<dyn IPushDeviceRepository>,
    pub oauth_identities: Arc<dyn IOAuthIdentityRepository>,
    pub access_token_blacklist: Arc<AccessTokenBlacklist>,
    /// Shared email service (Rails-style mailer sender). Cheap to clone via
    /// `Arc`; reuses the underlying reqwest client and template engine across
    /// requests instead of rebuilding them per handler invocation.
    pub email_service: Arc<EmailService>,
    /// Order placement and lifecycle domain service (stock + credit in one tx).
    pub order_service: Arc<OrderService>,
    /// Surplus domain service: proportional allocation, assembly approval
    /// and credit distribution.
    pub surplus_service: Arc<SurplusService>,
    /// Server-side aggregations for the admin and member dashboards.
    pub dashboard_analytics: Arc<DashboardAnalyticsService>,
    /// Inventory domain service: manual stock movements and the low-stock report.
    pub inventory: Arc<InventoryService>,
    /// Supplier quote aggregate detail.
    pub supplier_quote_service: Arc<SupplierQuoteService>,
    /// Purchase request aggregate detail.
    pub purchase_request_service: Arc<PurchaseRequestService>,
}

impl AppContainer {
    pub fn new(pool: DBPool, redis_pool: deadpool_redis::Pool, config: AppConfig) -> Self {
        let cache = Arc::new(crate::services::cache_service::CacheManager::from_pool(
            redis_pool.clone(),
            std::time::Duration::from_secs(3600),
        ));
        let email_service = Arc::new(EmailService::new(&config));
        let order_service = Arc::new(OrderService::new(
            pool.clone(),
            PixSettings::from_config(&config),
        ));
        let surplus_service = Arc::new(SurplusService::new(pool.clone()));
        let dashboard_analytics = Arc::new(DashboardAnalyticsService::new(pool.clone()));
        let inventory = Arc::new(InventoryService::new(pool.clone()));
        let supplier_quote_service = Arc::new(SupplierQuoteService::new(pool.clone()));
        let purchase_request_service = Arc::new(PurchaseRequestService::new(pool.clone()));

        let users_repo = Arc::new(UsersRepository::new(pool.clone()));

        // The first active JWT secret doubles as the audit anchor key
        // (domain-separated by the `audit-anchor-v1:` MAC prefix), the
        // same sharing every instance already needs for tokens.
        let audit_repo = AuditLogsRepository::new(pool.clone());
        let audit_repo = match config.jwt_secrets.first() {
            Some(signing) => audit_repo.with_anchor_secret(signing.secret.clone()),
            None => audit_repo,
        };

        Self {
            config: Arc::new(config),
            cache,
            users: users_repo.clone(),
            profiles: Arc::new(ProfilesRepository::new(pool.clone())),
            refresh_tokens: Arc::new(RefreshTokensRepository::new(pool.clone())),
            user_roles: Arc::new(UserRolesRepository::new(pool.clone())),
            roles: Arc::new(RolesRepository::new(pool.clone())),
            permissions: Arc::new(PermissionsRepository::new(pool.clone())),
            domain_audit_logs: Arc::new(audit_repo),
            magic_link_tokens: Arc::new(MagicLinkTokenRepository::new(pool.clone())),
            api_keys: Arc::new(ApiKeysRepository::new(pool.clone())),
            units: Arc::new(UnitsRepository::new(pool.clone())),
            members: Arc::new(MembersRepository::new(pool.clone())),
            membership_requests: Arc::new(MembershipRequestsRepository::new(pool.clone())),
            capital_shares: Arc::new(CapitalSharesRepository::new(pool.clone())),
            categories: Arc::new(CategoriesRepository::new(pool.clone())),
            suppliers: Arc::new(SuppliersRepository::new(pool.clone())),
            supplier_users: Arc::new(SupplierUsersRepository::new(pool.clone())),
            products: Arc::new(ProductsRepository::new(pool.clone())),
            orders: Arc::new(OrdersRepository::new(pool.clone())),
            order_items: Arc::new(OrderItemsRepository::new(pool.clone())),
            payments: Arc::new(PaymentsRepository::new(pool.clone())),
            purchase_requests: Arc::new(PurchaseRequestsRepository::new(pool.clone())),
            purchase_request_items: Arc::new(PurchaseRequestItemsRepository::new(pool.clone())),
            supplier_quotes: Arc::new(SupplierQuotesRepository::new(pool.clone())),
            supplier_quote_items: Arc::new(SupplierQuoteItemsRepository::new(pool.clone())),
            kyc_verifications: Arc::new(KycVerificationsRepository::new(pool.clone())),
            kyc_documents: Arc::new(KycDocumentsRepository::new(pool.clone())),
            credit_ledgers: Arc::new(CreditLedgersRepository::new(pool.clone())),
            financial_entries: Arc::new(FinancialEntriesRepository::new(pool.clone())),
            surpluses: Arc::new(SurplusesRepository::new(pool.clone())),
            surplus_distributions: Arc::new(SurplusDistributionsRepository::new(pool.clone())),
            stock_movements: Arc::new(StockMovementsRepository::new(pool.clone())),
            notifications: Arc::new(NotificationsRepository::new(pool.clone())),
            push_devices: Arc::new(PushDevicesRepository::new(pool.clone())),
            oauth_identities: Arc::new(OAuthIdentitiesRepository::new(pool)),
            access_token_blacklist: Arc::new(AccessTokenBlacklist::new(redis_pool)),
            email_service,
            order_service,
            surplus_service,
            dashboard_analytics,
            inventory,
            supplier_quote_service,
            purchase_request_service,
        }
    }
}

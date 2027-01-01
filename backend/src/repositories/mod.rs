pub mod access_token_blacklist;
pub mod api_keys_repository;
pub mod audit_logs_repository;
pub mod capital_shares_repository;
pub mod categories_repository;
pub mod container;
pub use container::AppContainer;
pub mod credit_ledgers_repository;
pub mod financial_entries_repository;
pub mod kyc_documents_repository;
pub mod kyc_verifications_repository;
pub mod magic_link_token_repository;
pub mod members_repository;
pub mod membership_requests_repository;
#[cfg(test)]
pub(crate) mod mocks;
pub mod notifications_repository;
pub mod oauth_identities_repository;
pub mod order_items_repository;
pub mod orders_repository;
pub mod payments_repository;
pub mod permissions_repository;
pub mod products_repository;
pub mod profiles_repository;
pub mod purchase_request_items_repository;
pub mod purchase_requests_repository;
pub mod push_devices_repository;
pub mod refresh_tokens_repository;
pub mod roles_repository;
pub mod stock_movements_repository;
pub mod supplier_quote_items_repository;
pub mod supplier_quotes_repository;
pub mod supplier_users_repository;
pub mod suppliers_repository;
pub mod surplus_distributions_repository;
pub mod surpluses_repository;
pub mod traits;
pub mod units_repository;
pub mod user_roles_repository;
pub mod users_repository;

#[cfg(test)]
mod contract_tests {
    use std::sync::Arc;

    use super::capital_shares_repository::MockICapitalShareRepository;
    use super::categories_repository::MockICategoryRepository;
    use super::credit_ledgers_repository::MockICreditLedgerRepository;
    use super::financial_entries_repository::MockIFinancialEntryRepository;
    use super::kyc_documents_repository::MockIKycDocumentRepository;
    use super::kyc_verifications_repository::MockIKycVerificationRepository;
    use super::members_repository::MockIMemberRepository;
    use super::membership_requests_repository::MockIMembershipRequestRepository;
    use super::notifications_repository::MockINotificationRepository;
    use super::oauth_identities_repository::MockIOAuthIdentityRepository;
    use super::order_items_repository::MockIOrderItemRepository;
    use super::orders_repository::MockIOrderRepository;
    use super::payments_repository::MockIPaymentRepository;
    use super::products_repository::MockIProductRepository;
    use super::purchase_request_items_repository::MockIPurchaseRequestItemRepository;
    use super::purchase_requests_repository::MockIPurchaseRequestRepository;
    use super::push_devices_repository::MockIPushDeviceRepository;
    use super::stock_movements_repository::MockIStockMovementRepository;
    use super::supplier_quote_items_repository::MockISupplierQuoteItemRepository;
    use super::supplier_quotes_repository::MockISupplierQuoteRepository;
    use super::supplier_users_repository::MockISupplierUserRepository;
    use super::suppliers_repository::MockISupplierRepository;
    use super::surplus_distributions_repository::MockISurplusDistributionRepository;
    use super::surpluses_repository::MockISurplusRepository;
    use super::traits::{
        ICapitalShareRepository, ICategoryRepository, ICreditLedgerRepository,
        IFinancialEntryRepository, IKycDocumentRepository, IKycVerificationRepository,
        IMemberRepository, IMembershipRequestRepository, INotificationRepository,
        IOAuthIdentityRepository, IOrderItemRepository, IOrderRepository, IPaymentRepository,
        IProductRepository, IPurchaseRequestItemRepository, IPurchaseRequestRepository,
        IPushDeviceRepository, IStockMovementRepository, ISupplierQuoteItemRepository,
        ISupplierQuoteRepository, ISupplierRepository, ISupplierUserRepository,
        ISurplusDistributionRepository, ISurplusRepository, IUnitRepository,
    };
    use super::units_repository::MockIUnitRepository;

    #[test]
    fn repository_traits_are_object_safe_and_mockable() {
        let units: Arc<dyn IUnitRepository> = Arc::new(MockIUnitRepository::new());
        let _ = Arc::clone(&units);
        let members: Arc<dyn IMemberRepository> = Arc::new(MockIMemberRepository::new());
        let _ = Arc::clone(&members);
        let membership_requests: Arc<dyn IMembershipRequestRepository> =
            Arc::new(MockIMembershipRequestRepository::new());
        let _ = Arc::clone(&membership_requests);
        let capital_shares: Arc<dyn ICapitalShareRepository> =
            Arc::new(MockICapitalShareRepository::new());
        let _ = Arc::clone(&capital_shares);
        let categories: Arc<dyn ICategoryRepository> = Arc::new(MockICategoryRepository::new());
        let _ = Arc::clone(&categories);
        let suppliers: Arc<dyn ISupplierRepository> = Arc::new(MockISupplierRepository::new());
        let _ = Arc::clone(&suppliers);
        let supplier_users: Arc<dyn ISupplierUserRepository> =
            Arc::new(MockISupplierUserRepository::new());
        let _ = Arc::clone(&supplier_users);
        let products: Arc<dyn IProductRepository> = Arc::new(MockIProductRepository::new());
        let _ = Arc::clone(&products);
        let orders: Arc<dyn IOrderRepository> = Arc::new(MockIOrderRepository::new());
        let _ = Arc::clone(&orders);
        let order_items: Arc<dyn IOrderItemRepository> = Arc::new(MockIOrderItemRepository::new());
        let _ = Arc::clone(&order_items);
        let payments: Arc<dyn IPaymentRepository> = Arc::new(MockIPaymentRepository::new());
        let _ = Arc::clone(&payments);
        let purchase_requests: Arc<dyn IPurchaseRequestRepository> =
            Arc::new(MockIPurchaseRequestRepository::new());
        let _ = Arc::clone(&purchase_requests);
        let purchase_request_items: Arc<dyn IPurchaseRequestItemRepository> =
            Arc::new(MockIPurchaseRequestItemRepository::new());
        let _ = Arc::clone(&purchase_request_items);
        let supplier_quotes: Arc<dyn ISupplierQuoteRepository> =
            Arc::new(MockISupplierQuoteRepository::new());
        let _ = Arc::clone(&supplier_quotes);
        let supplier_quote_items: Arc<dyn ISupplierQuoteItemRepository> =
            Arc::new(MockISupplierQuoteItemRepository::new());
        let _ = Arc::clone(&supplier_quote_items);
        let kyc_verifications: Arc<dyn IKycVerificationRepository> =
            Arc::new(MockIKycVerificationRepository::new());
        let _ = Arc::clone(&kyc_verifications);
        let kyc_documents: Arc<dyn IKycDocumentRepository> =
            Arc::new(MockIKycDocumentRepository::new());
        let _ = Arc::clone(&kyc_documents);
        let credit_ledgers: Arc<dyn ICreditLedgerRepository> =
            Arc::new(MockICreditLedgerRepository::new());
        let _ = Arc::clone(&credit_ledgers);
        let financial_entries: Arc<dyn IFinancialEntryRepository> =
            Arc::new(MockIFinancialEntryRepository::new());
        let _ = Arc::clone(&financial_entries);
        let surpluses: Arc<dyn ISurplusRepository> = Arc::new(MockISurplusRepository::new());
        let _ = Arc::clone(&surpluses);
        let surplus_distributions: Arc<dyn ISurplusDistributionRepository> =
            Arc::new(MockISurplusDistributionRepository::new());
        let _ = Arc::clone(&surplus_distributions);
        let stock_movements: Arc<dyn IStockMovementRepository> =
            Arc::new(MockIStockMovementRepository::new());
        let _ = Arc::clone(&stock_movements);
        let notifications: Arc<dyn INotificationRepository> =
            Arc::new(MockINotificationRepository::new());
        let _ = Arc::clone(&notifications);
        let push_devices: Arc<dyn IPushDeviceRepository> =
            Arc::new(MockIPushDeviceRepository::new());
        let _ = Arc::clone(&push_devices);
        let oauth_identities: Arc<dyn IOAuthIdentityRepository> =
            Arc::new(MockIOAuthIdentityRepository::new());
        let _ = Arc::clone(&oauth_identities);
    }
}

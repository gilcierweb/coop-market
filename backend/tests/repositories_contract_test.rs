use std::sync::Arc;

use backend::repositories::traits::{
    ICapitalShareRepository, ICategoryRepository, ICreditLedgerRepository,
    IFinancialEntryRepository, IKycDocumentRepository, IKycVerificationRepository,
    IMemberRepository, INotificationRepository, IOAuthIdentityRepository, IOrderItemRepository,
    IOrderRepository, IPaymentRepository, IProductRepository, IPurchaseRequestItemRepository,
    IPurchaseRequestRepository, IPushDeviceRepository, IStockMovementRepository,
    ISupplierQuoteItemRepository, ISupplierQuoteRepository, ISupplierRepository,
    ISupplierUserRepository, ISurplusDistributionRepository, ISurplusRepository, IUnitRepository,
};

use backend::repositories::capital_shares_repository::MockICapitalShareRepository;
use backend::repositories::categories_repository::MockICategoryRepository;
use backend::repositories::credit_ledgers_repository::MockICreditLedgerRepository;
use backend::repositories::financial_entries_repository::MockIFinancialEntryRepository;
use backend::repositories::kyc_documents_repository::MockIKycDocumentRepository;
use backend::repositories::kyc_verifications_repository::MockIKycVerificationRepository;
use backend::repositories::members_repository::MockIMemberRepository;
use backend::repositories::notifications_repository::MockINotificationRepository;
use backend::repositories::oauth_identities_repository::MockIOAuthIdentityRepository;
use backend::repositories::order_items_repository::MockIOrderItemRepository;
use backend::repositories::orders_repository::MockIOrderRepository;
use backend::repositories::payments_repository::MockIPaymentRepository;
use backend::repositories::products_repository::MockIProductRepository;
use backend::repositories::purchase_request_items_repository::MockIPurchaseRequestItemRepository;
use backend::repositories::purchase_requests_repository::MockIPurchaseRequestRepository;
use backend::repositories::push_devices_repository::MockIPushDeviceRepository;
use backend::repositories::stock_movements_repository::MockIStockMovementRepository;
use backend::repositories::supplier_quote_items_repository::MockISupplierQuoteItemRepository;
use backend::repositories::supplier_quotes_repository::MockISupplierQuoteRepository;
use backend::repositories::supplier_users_repository::MockISupplierUserRepository;
use backend::repositories::suppliers_repository::MockISupplierRepository;
use backend::repositories::surplus_distributions_repository::MockISurplusDistributionRepository;
use backend::repositories::surpluses_repository::MockISurplusRepository;
use backend::repositories::units_repository::MockIUnitRepository;

#[test]
fn repository_traits_are_object_safe_and_mockable() {
    let units: Arc<dyn IUnitRepository> = Arc::new(MockIUnitRepository::new());
    let _ = Arc::clone(&units);
    let members: Arc<dyn IMemberRepository> = Arc::new(MockIMemberRepository::new());
    let _ = Arc::clone(&members);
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
    let push_devices: Arc<dyn IPushDeviceRepository> = Arc::new(MockIPushDeviceRepository::new());
    let _ = Arc::clone(&push_devices);
    let oauth_identities: Arc<dyn IOAuthIdentityRepository> =
        Arc::new(MockIOAuthIdentityRepository::new());
    let _ = Arc::clone(&oauth_identities);
}

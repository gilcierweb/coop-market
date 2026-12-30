// The enum catalog is authored ahead of its consumers within the rbac plan
// (engine, builder, guards); the crate level allow matches models/role.rs.
#![allow(dead_code)]

use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AbilityAction {
    Read,
    Create,
    Update,
    Delete,
    Manage,
}

impl AbilityAction {
    pub fn as_code(self) -> &'static str {
        match self {
            AbilityAction::Read => "read",
            AbilityAction::Create => "create",
            AbilityAction::Update => "update",
            AbilityAction::Delete => "delete",
            AbilityAction::Manage => "manage",
        }
    }

    /// The i18n key of the human readable label of the action.
    pub fn label_key(self) -> &'static str {
        match self {
            AbilityAction::Read => "authorization.actions.read",
            AbilityAction::Create => "authorization.actions.create",
            AbilityAction::Update => "authorization.actions.update",
            AbilityAction::Delete => "authorization.actions.delete",
            AbilityAction::Manage => "authorization.actions.manage",
        }
    }

    /// Parses an action code from a permission code segment.
    /// Unknown segments return None and callers must fail closed.
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "read" => Some(AbilityAction::Read),
            "create" => Some(AbilityAction::Create),
            "update" => Some(AbilityAction::Update),
            "delete" => Some(AbilityAction::Delete),
            "manage" => Some(AbilityAction::Manage),
            _ => None,
        }
    }
}

/// Every action variant, derived once so expansions stay enum driven.
pub const ALL_ACTIONS: [AbilityAction; 5] = [
    AbilityAction::Read,
    AbilityAction::Create,
    AbilityAction::Update,
    AbilityAction::Delete,
    AbilityAction::Manage,
];

/// The four concrete actions a permission code can grant (`manage` is a rule
/// wildcard, never a stored permission code).
pub const CRUD_ACTIONS: [AbilityAction; 4] = [
    AbilityAction::Read,
    AbilityAction::Create,
    AbilityAction::Update,
    AbilityAction::Delete,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AbilityResource {
    All,
    AuditLogs,
    CapitalShares,
    Categories,
    CreditLedgers,
    FinancialEntries,
    KycDocuments,
    KycVerifications,
    Members,
    Notifications,
    OAuthIdentities,
    OrderItems,
    Orders,
    Payments,
    Permissions,
    Products,
    Profiles,
    PurchaseRequestItems,
    PurchaseRequests,
    PushDevices,
    Roles,
    StockMovements,
    SupplierQuoteItems,
    SupplierQuotes,
    SupplierUsers,
    Suppliers,
    SurplusDistributions,
    Surpluses,
    Units,
    Upload,
    Users,
}

impl AbilityResource {
    pub fn as_code(self) -> &'static str {
        match self {
            AbilityResource::All => "all",
            AbilityResource::AuditLogs => "audit_logs",
            AbilityResource::CapitalShares => "capital_shares",
            AbilityResource::Categories => "categories",
            AbilityResource::CreditLedgers => "credit_ledgers",
            AbilityResource::FinancialEntries => "financial_entries",
            AbilityResource::KycDocuments => "kyc_documents",
            AbilityResource::KycVerifications => "kyc_verifications",
            AbilityResource::Members => "members",
            AbilityResource::Notifications => "notifications",
            AbilityResource::OAuthIdentities => "oauth_identities",
            AbilityResource::OrderItems => "order_items",
            AbilityResource::Orders => "orders",
            AbilityResource::Payments => "payments",
            AbilityResource::Permissions => "permissions",
            AbilityResource::Products => "products",
            AbilityResource::Profiles => "profiles",
            AbilityResource::PurchaseRequestItems => "purchase_request_items",
            AbilityResource::PurchaseRequests => "purchase_requests",
            AbilityResource::PushDevices => "push_devices",
            AbilityResource::Roles => "roles",
            AbilityResource::StockMovements => "stock_movements",
            AbilityResource::SupplierQuoteItems => "supplier_quote_items",
            AbilityResource::SupplierQuotes => "supplier_quotes",
            AbilityResource::SupplierUsers => "supplier_users",
            AbilityResource::Suppliers => "suppliers",
            AbilityResource::SurplusDistributions => "surplus_distributions",
            AbilityResource::Surpluses => "surpluses",
            AbilityResource::Units => "units",
            AbilityResource::Upload => "upload",
            AbilityResource::Users => "users",
        }
    }

    /// The i18n key of the human readable label of the resource.
    pub fn label_key(self) -> &'static str {
        match self {
            AbilityResource::All => "authorization.resources.all",
            AbilityResource::AuditLogs => "authorization.resources.audit_logs",
            AbilityResource::CapitalShares => "authorization.resources.capital_shares",
            AbilityResource::Categories => "authorization.resources.categories",
            AbilityResource::CreditLedgers => "authorization.resources.credit_ledgers",
            AbilityResource::FinancialEntries => "authorization.resources.financial_entries",
            AbilityResource::KycDocuments => "authorization.resources.kyc_documents",
            AbilityResource::KycVerifications => "authorization.resources.kyc_verifications",
            AbilityResource::Members => "authorization.resources.members",
            AbilityResource::Notifications => "authorization.resources.notifications",
            AbilityResource::OAuthIdentities => "authorization.resources.oauth_identities",
            AbilityResource::OrderItems => "authorization.resources.order_items",
            AbilityResource::Orders => "authorization.resources.orders",
            AbilityResource::Payments => "authorization.resources.payments",
            AbilityResource::Permissions => "authorization.resources.permissions",
            AbilityResource::Products => "authorization.resources.products",
            AbilityResource::Profiles => "authorization.resources.profiles",
            AbilityResource::PurchaseRequestItems => {
                "authorization.resources.purchase_request_items"
            },
            AbilityResource::PurchaseRequests => "authorization.resources.purchase_requests",
            AbilityResource::PushDevices => "authorization.resources.push_devices",
            AbilityResource::Roles => "authorization.resources.roles",
            AbilityResource::StockMovements => "authorization.resources.stock_movements",
            AbilityResource::SupplierQuoteItems => "authorization.resources.supplier_quote_items",
            AbilityResource::SupplierQuotes => "authorization.resources.supplier_quotes",
            AbilityResource::SupplierUsers => "authorization.resources.supplier_users",
            AbilityResource::Suppliers => "authorization.resources.suppliers",
            AbilityResource::SurplusDistributions => {
                "authorization.resources.surplus_distributions"
            },
            AbilityResource::Surpluses => "authorization.resources.surpluses",
            AbilityResource::Units => "authorization.resources.units",
            AbilityResource::Upload => "authorization.resources.upload",
            AbilityResource::Users => "authorization.resources.users",
        }
    }

    /// Parses a resource code from a permission code segment.
    /// Unknown segments return None and callers must fail closed.
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "all" => Some(AbilityResource::All),
            "audit_logs" => Some(AbilityResource::AuditLogs),
            "capital_shares" => Some(AbilityResource::CapitalShares),
            "categories" => Some(AbilityResource::Categories),
            "credit_ledgers" => Some(AbilityResource::CreditLedgers),
            "financial_entries" => Some(AbilityResource::FinancialEntries),
            "kyc_documents" => Some(AbilityResource::KycDocuments),
            "kyc_verifications" => Some(AbilityResource::KycVerifications),
            "members" => Some(AbilityResource::Members),
            "notifications" => Some(AbilityResource::Notifications),
            "oauth_identities" => Some(AbilityResource::OAuthIdentities),
            "order_items" => Some(AbilityResource::OrderItems),
            "orders" => Some(AbilityResource::Orders),
            "payments" => Some(AbilityResource::Payments),
            "permissions" => Some(AbilityResource::Permissions),
            "products" => Some(AbilityResource::Products),
            "profiles" => Some(AbilityResource::Profiles),
            "purchase_request_items" => Some(AbilityResource::PurchaseRequestItems),
            "purchase_requests" => Some(AbilityResource::PurchaseRequests),
            "push_devices" => Some(AbilityResource::PushDevices),
            "roles" => Some(AbilityResource::Roles),
            "stock_movements" => Some(AbilityResource::StockMovements),
            "supplier_quote_items" => Some(AbilityResource::SupplierQuoteItems),
            "supplier_quotes" => Some(AbilityResource::SupplierQuotes),
            "supplier_users" => Some(AbilityResource::SupplierUsers),
            "suppliers" => Some(AbilityResource::Suppliers),
            "surplus_distributions" => Some(AbilityResource::SurplusDistributions),
            "surpluses" => Some(AbilityResource::Surpluses),
            "units" => Some(AbilityResource::Units),
            "upload" => Some(AbilityResource::Upload),
            "users" => Some(AbilityResource::Users),
            _ => None,
        }
    }
}

/// The admin domain: every concrete resource the `/admin` scope can serve.
/// The `All` wildcard is excluded because a domain membership check must name
/// the resource it protects.
pub const DOMAIN_RESOURCES: [AbilityResource; 30] = [
    AbilityResource::AuditLogs,
    AbilityResource::CapitalShares,
    AbilityResource::Categories,
    AbilityResource::CreditLedgers,
    AbilityResource::FinancialEntries,
    AbilityResource::KycDocuments,
    AbilityResource::KycVerifications,
    AbilityResource::Members,
    AbilityResource::Notifications,
    AbilityResource::OAuthIdentities,
    AbilityResource::OrderItems,
    AbilityResource::Orders,
    AbilityResource::Payments,
    AbilityResource::Permissions,
    AbilityResource::Products,
    AbilityResource::Profiles,
    AbilityResource::PurchaseRequestItems,
    AbilityResource::PurchaseRequests,
    AbilityResource::PushDevices,
    AbilityResource::Roles,
    AbilityResource::StockMovements,
    AbilityResource::SupplierQuoteItems,
    AbilityResource::SupplierQuotes,
    AbilityResource::SupplierUsers,
    AbilityResource::Suppliers,
    AbilityResource::SurplusDistributions,
    AbilityResource::Surpluses,
    AbilityResource::Units,
    AbilityResource::Upload,
    AbilityResource::Users,
];

/// Effect stored on the `roles_permissions` link as a SMALLINT.
/// The Rust model is the single source of truth: Postgres stores the integer
/// and does not validate the value list (no CHECK constraint, AGENTS.md
/// database conventions). Unknown values read from the database map to
/// `Cannot` so a future enum value never silently widens access.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i16)]
pub enum PermissionEffect {
    Can = 0,
    Cannot = 1,
}

impl PermissionEffect {
    pub fn as_i16(self) -> i16 {
        self as i16
    }

    /// Fail closed: any value the model does not define reads as cannot.
    pub fn from_i16(value: i16) -> Self {
        match value {
            0 => PermissionEffect::Can,
            _ => PermissionEffect::Cannot,
        }
    }
}

/// The effective permissions of a subject: the class level authorities
/// granted and the ones denied (the CanCanCan `permissions`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Permissions {
    /// The granted `resource:action` authorities.
    pub can: std::collections::HashSet<String>,
    /// The denied `resource:action` authorities.
    pub cannot: std::collections::HashSet<String>,
}

/// Write time metadata of a scoped role: which resource type the role
/// restricts to and which record id. `resource_id = None` means the role is
/// scoped to the authenticated subject itself (self scope).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleScope {
    pub resource_type: String,
    pub resource_id: Option<Uuid>,
}

#[cfg(test)]
mod tests {
    use super::{ALL_ACTIONS, AbilityAction, AbilityResource, DOMAIN_RESOURCES, PermissionEffect};

    #[test]
    fn from_i16_maps_can_and_cannot() {
        assert_eq!(PermissionEffect::from_i16(0), PermissionEffect::Can);
        assert_eq!(PermissionEffect::from_i16(1), PermissionEffect::Cannot);
    }

    #[test]
    fn from_i16_unknown_value_is_cannot() {
        for value in [-1, 2, 7, 999] {
            assert_eq!(PermissionEffect::from_i16(value), PermissionEffect::Cannot);
        }
    }

    #[test]
    fn resource_codes_round_trip_and_parse_unknown_to_none() {
        for resource in DOMAIN_RESOURCES {
            assert_eq!(
                AbilityResource::from_code(resource.as_code()),
                Some(resource)
            );
        }
        assert_eq!(
            AbilityResource::from_code("all"),
            Some(AbilityResource::All)
        );
        assert_eq!(AbilityResource::from_code("documnets"), None);
    }

    #[test]
    fn action_codes_round_trip() {
        for action in ALL_ACTIONS {
            assert_eq!(AbilityAction::from_code(action.as_code()), Some(action));
        }
    }

    #[test]
    fn domain_resources_exclude_all() {
        assert!(!DOMAIN_RESOURCES.contains(&AbilityResource::All));
        assert_eq!(DOMAIN_RESOURCES.len(), 30);
    }
}

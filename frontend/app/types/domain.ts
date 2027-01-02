export type UnitStatus = 'Active' | 'Inactive'
export type MemberStatus = 'Pending' | 'Active' | 'Delinquent' | 'Suspended' | 'Terminated'
export type CapitalSharePaymentStatus = 'Pending' | 'Paid' | 'Cancelled'
export type SupplierStatus = 'Active' | 'Inactive'
export type UnitOfMeasure = 'Kg' | 'G' | 'Literal' | 'Milliliter' | 'Unit' | 'Pack' | 'Dozen' | 'Box'
export type ProductStatus = 'Active' | 'Inactive'
export type OrderStatus = 'Open' | 'Confirmed' | 'PickedUp' | 'Cancelled'
export type OrderPaymentMethod = 'Upfront' | 'MutualCredit' | 'Pix'
export type PaymentPurpose = 'CapitalShare' | 'CreditSettlement' | 'Order'
export type PaymentMethod = 'Pix' | 'Card' | 'Cash' | 'BankTransfer'
export type PaymentStatus = 'Pending' | 'Confirmed' | 'Failed' | 'Refunded'
export type PurchaseRequestStatus = 'Draft' | 'Submitted' | 'Quoted' | 'Approved' | 'Rejected'
export type SupplierQuoteStatus = 'Submitted' | 'Accepted' | 'Rejected' | 'Expired'
export type KycStatus = 'Pending' | 'Approved' | 'Rejected'
export type KycDocumentType = 'IdFront' | 'IdBack' | 'Selfie'
export type FinancialEntryType = 'Contribution' | 'Purchase' | 'Sale' | 'Refund' | 'Adjustment' | 'SurplusDistribution'
export type SurplusStatus = 'Calculated' | 'Approved' | 'Distributed'
export type DistributionCriteria = 'Purchases' | 'Equal'
// Wire shape is the Rust enum variant name (serde default), matching
// backend StockMovementType: PurchaseReceipt, OrderReserved, OrderReleased,
// AdjustmentIn, AdjustmentOut.
export type StockMovementType =
  | 'PurchaseReceipt'
  | 'OrderReserved'
  | 'OrderReleased'
  | 'AdjustmentIn'
  | 'AdjustmentOut'
export type NotificationChannel = 'Email' | 'Sms' | 'WhatsApp' | 'Push'
export type NotificationKind = 'CreditLimitWarning' | 'LowStock' | 'OrderStatus' | 'SurplusDistributed' | 'MembershipStatus'
export type NotificationStatus = 'Pending' | 'Sent' | 'Failed' | 'Read'
export type PushPlatform = 'Android' | 'Ios'
export type OAuthProvider = 'Google' | 'Apple'

export interface Unit {
  id: string
  name: string
  city: string
  state: string
  status: UnitStatus
  created_at: string
  updated_at: string
}

export interface Member {
  id: string
  user_id: string
  unit_id: string
  membership_number: string
  status: MemberStatus
  joined_at: string | null
  created_at: string
  updated_at: string
}

export type MembershipRequestStatus = 'Pending' | 'Approved' | 'Rejected'

export interface MembershipRequest {
  id: string
  user_id: string
  unit_id: string
  full_name: string
  phone: string | null
  message: string | null
  status: MembershipRequestStatus
  reviewed_by: string | null
  reviewed_at: string | null
  rejection_reason: string | null
  created_at: string
  updated_at: string
}

export interface CapitalShare {
  id: string
  member_id: string
  amount_cents: number
  payment_status: CapitalSharePaymentStatus
  paid_at: string | null
  created_at: string
  updated_at: string
}

export interface Category {
  id: string
  name: string
  slug: string
  created_at: string
  updated_at: string
}

export interface Supplier {
  id: string
  legal_name: string
  trade_name: string | null
  tax_id: string
  email: string | null
  phone: string | null
  status: SupplierStatus
  created_at: string
  updated_at: string
}

export interface SupplierUser {
  id: string
  supplier_id: string
  user_id: string
  created_at: string
  updated_at: string
}

export interface Product {
  id: string
  unit_id: string
  category_id: string
  supplier_id: string | null
  name: string
  description: string | null
  unit_of_measure: UnitOfMeasure
  market_price_cents: number
  cost_price_cents: number | null
  discount_percent: number
  barcode: string | null
  brand: string | null
  expires_on: string | null
  stock_quantity: number
  min_stock_quantity: number
  status: ProductStatus
  created_at: string
  updated_at: string
}

export interface Order {
  id: string
  member_id: string
  unit_id: string
  status: OrderStatus
  payment_method: OrderPaymentMethod
  total_amount_cents: number
  created_at: string
  updated_at: string
  pickup_code: string
}

export interface OrderItem {
  id: string
  order_id: string
  product_id: string
  quantity: number
  unit_price_cents: number
  created_at: string
}

export interface Payment {
  id: string
  member_id: string
  purpose: PaymentPurpose
  order_id: string | null
  capital_share_id: string | null
  amount_cents: number
  method: PaymentMethod
  status: PaymentStatus
  gateway_reference: string | null
  paid_at: string | null
  created_at: string
  updated_at: string
}

export interface PurchaseRequest {
  id: string
  created_by: string
  status: PurchaseRequestStatus
  created_at: string
  updated_at: string
}

export interface PurchaseRequestItem {
  id: string
  purchase_request_id: string
  product_id: string
  quantity: number
}

export interface SupplierQuote {
  id: string
  purchase_request_id: string
  supplier_id: string
  status: SupplierQuoteStatus
  valid_until: string | null
  created_at: string
  updated_at: string
}

export interface SupplierQuoteItem {
  id: string
  quote_id: string
  purchase_request_item_id: string
  unit_price_cents: number
}

export interface KycVerification {
  id: string
  member_id: string
  status: KycStatus
  reviewed_by: string | null
  reviewed_at: string | null
  rejection_reason: string | null
  created_at: string
  updated_at: string
}

export interface KycDocument {
  id: string
  verification_id: string
  document_type: KycDocumentType
  storage_key: string
  created_at: string
}

export interface CreditLedger {
  id: string
  member_id: string
  credit_limit_cents: number
  balance_cents: number
  created_at: string
  updated_at: string
}

export interface FinancialEntry {
  id: string
  member_id: string
  order_id: string | null
  payment_id: string | null
  surplus_id: string | null
  reverses_entry_id: string | null
  entry_type: FinancialEntryType
  amount_cents: number
  reference_note: string | null
  created_by: string
  created_at: string
}

export interface Surplus {
  id: string
  unit_id: string
  period_start: string
  period_end: string
  total_amount_cents: number
  distribution_criteria: DistributionCriteria
  status: SurplusStatus
  assembly_minutes_reference: string | null
  approved_by: string | null
  approved_at: string | null
  created_at: string
  updated_at: string
}

export interface SurplusDistribution {
  id: string
  surplus_id: string
  member_id: string
  amount_cents: number
  paid_at: string | null
  created_at: string
}

export interface StockMovement {
  id: string
  product_id: string
  movement_type: StockMovementType
  quantity: number
  order_id: string | null
  purchase_request_id: string | null
  reference_note: string | null
  created_by: string
  created_at: string
}

export interface Notification {
  id: string
  user_id: string
  channel: NotificationChannel
  kind: NotificationKind
  status: NotificationStatus
  title: string
  body: string
  sent_at: string | null
  read_at: string | null
  created_at: string
}

export interface PushDevice {
  id: string
  user_id: string
  platform: PushPlatform
  push_token: string
  last_seen_at: string | null
  created_at: string
}

export interface OAuthIdentity {
  id: string
  user_id: string
  provider: OAuthProvider
  provider_user_id: string
  email: string | null
  created_at: string
  updated_at: string
}

// Public portal catalog. This is the safe projection of Product served without
// an admin session: it omits supplier, minimum stock and exact stock quantity.
export interface CatalogProduct {
  id: string
  unit_id: string
  category_id: string
  name: string
  unit_of_measure: UnitOfMeasure
  market_price_cents: number
  // The backend computes it from market price and discount, so it is always
  // present on the portal wire.
  member_price_cents: number
  discount_percent: number
  available: boolean
}

export interface CatalogPagination {
  page: number
  per_page: number
  total: number
  total_pages: number
  has_next: boolean
  has_prev: boolean
}

export interface CatalogProductPage {
  data: CatalogProduct[]
  pagination: CatalogPagination
  unit_id: string | null
}

// Enriched order line returned by the portal detail endpoint: the backend
// joins the product name so the member never renders a bare product UUID.
export interface PortalOrderItem {
  id: string
  product_id: string
  product_name: string
  quantity: number
  unit_price_cents: number
  line_total_cents: number
}

export interface PortalPixPayment {
  payment_id: string
  status: PaymentStatus
  txid: string
  br_code: string | null
  amount_cents: number
  paid_at: string | null
}

export interface PortalOrderDetail {
  order: Order
  items: PortalOrderItem[]
  pix: PortalPixPayment | null
}

// Purchase-volume snapshot of the current period for the surplus simulator.
export interface PortalSurplusEstimate {
  period_start: string
  period_end: string
  member_volume_cents: number
  unit_total_volume_cents: number
}

// Admin orders analytics for the dashboard charts: zero-filled per-day
// windows plus the all-time status distribution.
export interface AdminOrdersAnalytics {
  window_days: number
  orders_per_day: { date: string; count: number }[]
  revenue_per_day: { date: string; revenue_cents: number }[]
  orders_by_status: { status: string; count: number }[]
}

export interface AdminMemberStatusCount {
  status: string
  count: number
}

// Member-scoped orders analytics for the portal dashboard.
export interface PortalOrdersAnalytics {
  window_months: number
  orders_per_month: { month: string; total_cents: number; count: number }[]
  orders_by_status: { status: string; count: number }[]
}

export interface CreditBalancePoint {
  date: string
  balance_cents: number
}

// Ledger entry types of the portal statement, serialized by the backend as
// their Rust variant names (the smallint_enum shape). Named apart from the
// admin FinancialEntryType, which models a different surface.
export type PortalStatementEntryType =
  | 'PurchaseDebit'
  | 'PaymentCredit'
  | 'Reversal'
  | 'AdjustmentCredit'
  | 'AdjustmentDebit'
  | 'SurplusCredit'

// One append-only row of the member's credit statement.
export interface PortalStatementEntry {
  id: string
  member_id: string
  order_id: string | null
  payment_id: string | null
  surplus_id: string | null
  reverses_entry_id: string | null
  entry_type: PortalStatementEntryType
  amount_cents: number
  reference_note: string | null
  created_by: string
  created_at: string
}

export interface PortalStatement {
  credit_limit_cents: number
  // Derived by the backend from the append-only entries, never from the
  // editable credit ledger projection.
  balance_cents: number
  entries: PortalStatementEntry[]
}

export interface PortalMemberCard {
  membership_number: string
  status: MemberStatus
  joined_at: string | null
  unit: {
    name: string
    city: string
    state: string
  }
}

// The create endpoint parses the smallint enum from its lowercase wire labels
// (OrderPaymentMethod::parse), while Order.payment_method serializes as the
// Rust variant name. The request discriminant therefore differs from the
// response type above.
export type PortalPaymentMethodInput = 'upfront' | 'mutual_credit' | 'pix'

export interface CreatePortalOrderItem {
  product_id: string
  quantity: number
}

export interface CreatePortalOrderPayload {
  payment_method: PortalPaymentMethodInput
  items: CreatePortalOrderItem[]
}

// The placement response returns the raw order items (without product names).
export interface PortalOrderPlacement {
  order: Order
  items: OrderItem[]
  pix: PortalPixPayment | null
}

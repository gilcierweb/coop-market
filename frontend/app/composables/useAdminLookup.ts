import { normalizeResourceResponse } from '~/utils/admin-resources'

export type LookupEntity =
  | 'roles'
  | 'users'
  | 'audit_logs'
  | 'units'
  | 'categories'
  | 'suppliers'
  | 'members'
  | 'products'
  | 'orders'
  | 'purchase_requests'
  | 'supplier_quotes'
  | 'kyc_verifications'
  | 'surpluses'

type EntityItem = {
  id: string
  code?: string
  name?: string
  display_name?: string
  legal_name?: string
  trade_name?: string
  first_name?: string
  last_name?: string
  email?: string
  title?: string
  description?: string
  original_file_name?: string
  customer_code?: string
  provider_reference?: string
  fiscal_provider_reference?: string
  host?: string
  company_id?: string
  customer_id?: string
  invoice_number?: string
  object_key?: string
  action?: string
  resource_type?: string
  membership_number?: string
}

const ENDPOINTS: Record<LookupEntity, string> = {
  roles: '/admin/roles',
  users: '/admin/users',
  audit_logs: '/admin/audit-logs',
  units: '/admin/units',
  categories: '/admin/categories',
  suppliers: '/admin/suppliers',
  members: '/admin/members',
  products: '/admin/products',
  orders: '/admin/orders',
  purchase_requests: '/admin/purchase-requests',
  supplier_quotes: '/admin/supplier-quotes',
  kyc_verifications: '/admin/kyc-verifications',
  surpluses: '/admin/surpluses',
}

function getLabel(entity: LookupEntity, item?: EntityItem): string {
  if (!item) return '-'

  switch (entity) {
    case 'roles':
      return item.name || item.id
    case 'users':
      return item.display_name || `${item.first_name || ''} ${item.last_name || ''}`.trim() || item.email || item.id
    case 'audit_logs':
      return item.action || item.resource_type || item.id
    case 'units':
    case 'categories':
    case 'products':
      return item.name || item.id
    case 'suppliers':
      return item.name || item.legal_name || item.trade_name || item.id
    case 'members':
      return item.membership_number || item.id
    case 'orders':
      return `Pedido #${item.id.slice(0, 8)}`
    case 'purchase_requests':
      return `Requisição #${item.id.slice(0, 8)}`
    case 'supplier_quotes':
      return `Cotação #${item.id.slice(0, 8)}`
    case 'kyc_verifications':
      return `Verificação #${item.id.slice(0, 8)}`
    case 'surpluses':
      return item.name || `Sobra #${item.id.slice(0, 8)}`
    default:
      return item.name || item.id
  }
}

export function useAdminLookup() {
  const api = useApi()

  const itemsByEntity = useState<Partial<Record<LookupEntity, EntityItem[]>>>(
    'admin-lookup-items',
    () => ({}),
  )
  const loadingByEntity = useState<Partial<Record<LookupEntity, boolean>>>(
    'admin-lookup-loading',
    () => ({}),
  )
  const loadedByEntity = useState<Partial<Record<LookupEntity, boolean>>>(
    'admin-lookup-loaded',
    () => ({}),
  )
  const errorByEntity = useState<Partial<Record<LookupEntity, string>>>(
    'admin-lookup-error',
    () => ({}),
  )

  async function load(entity: LookupEntity) {
    if (loadedByEntity.value[entity] || loadingByEntity.value[entity]) return

    const endpoint = ENDPOINTS[entity]
    if (!endpoint) {
      if (import.meta.dev) {
        console.warn(`[useAdminLookup] Unknown entity: "${entity}". Add it to ENDPOINTS to enable loading.`)
      }
      return
    }

    loadingByEntity.value = { ...loadingByEntity.value, [entity]: true }
    try {
      const payload = await api.get<any>(endpoint)
      itemsByEntity.value = {
        ...itemsByEntity.value,
        [entity]: normalizeResourceResponse(payload) as EntityItem[],
      }
      loadedByEntity.value = { ...loadedByEntity.value, [entity]: true }
      errorByEntity.value = { ...errorByEntity.value, [entity]: undefined }
    } catch (error: any) {
      itemsByEntity.value = { ...itemsByEntity.value, [entity]: [] }
      errorByEntity.value = {
        ...errorByEntity.value,
        [entity]: error?.data?.error?.message || error?.statusMessage || 'Failed to load',
      }
    } finally {
      loadingByEntity.value = { ...loadingByEntity.value, [entity]: false }
    }
  }

  function getItems(entity: LookupEntity): EntityItem[] {
    return itemsByEntity.value[entity] || []
  }

  function getError(entity: LookupEntity): string | undefined {
    return errorByEntity.value[entity]
  }

  function isLoading(entity: LookupEntity): boolean {
    return loadingByEntity.value[entity] || false
  }

  function isLoaded(entity: LookupEntity): boolean {
    return loadedByEntity.value[entity] || false
  }

  function resolveLabel(entity: LookupEntity, id?: string | null): string {
    if (!id) return '-'
    const item = getItems(entity).find((entry) => entry.id === id)
    return getLabel(entity, item) || id
  }

  function invalidate(entity?: LookupEntity) {
    if (!entity) {
      itemsByEntity.value = {}
      loadingByEntity.value = {}
      loadedByEntity.value = {}
      return
    }

    itemsByEntity.value = { ...itemsByEntity.value, [entity]: [] }
    loadingByEntity.value = { ...loadingByEntity.value, [entity]: false }
    loadedByEntity.value = { ...loadedByEntity.value, [entity]: false }
  }

  return {
    load,
    getItems,
    getError,
    isLoading,
    isLoaded,
    resolveLabel,
    invalidate,
  }
}

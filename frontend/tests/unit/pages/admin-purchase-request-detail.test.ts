import { describe, expect, it, vi, beforeEach } from 'vitest'
import { mount } from '@vue/test-utils'

vi.unmock('vue')
import { computed, nextTick, onMounted, ref } from 'vue'

const globalScope = globalThis as any
globalScope.computed = computed
globalScope.ref = ref
globalScope.onMounted = onMounted
globalScope.definePageMeta = () => {}
globalScope.useLocalePath = () => (path: string) => path
globalScope.useI18n = () => ({ t: (key: string) => key, te: () => true })

const REQUEST_ID = '11111111-1111-4111-8111-111111111111'
const ITEM_ID = '22222222-2222-4222-8222-222222222222'
const PRODUCT_ID = '33333333-3333-4333-8333-333333333333'

globalScope.useRoute = () => ({ path: `/admin/purchase-requests/${REQUEST_ID}`, params: { id: REQUEST_ID }, query: {} })
const request = vi.fn()
globalScope.useApi = () => ({ request })

async function flush() {
  await nextTick()
  await Promise.resolve()
  await nextTick()
  await Promise.resolve()
  await nextTick()
}

describe('admin purchase request detail page', () => {
  beforeEach(() => { request.mockReset() })

  it('renders requester and requested items without raw ids', async () => {
    request.mockResolvedValue({
      request: { id: REQUEST_ID, created_by: '99999999-9999-4999-8999-999999999999', status: 'Quoting', created_at: '2027-01-02T11:43:47Z', updated_at: '2027-01-02T11:43:47Z' },
      requester_name: 'Maria Compras',
      items: [{ purchase_request_item_id: ITEM_ID, product_id: PRODUCT_ID, product_name: 'Feijao 1kg', unit_of_measure: 'Kg', requested_quantity: 12 }],
    })

    const { default: Page } = await import('@/app/pages/admin/purchase-requests/[id]/index.vue')
    const wrapper = mount(Page, { global: { mocks: { $t: (k: string) => k }, stubs: { AdminBreadcrumb: true, NuxtLink: { template: '<a><slot /></a>' }, AppEmptyState: true } } })
    await flush()

    const text = wrapper.text()
    expect(text).toContain('Maria Compras')
    expect(text).toContain('Feijao 1kg')
    expect(text).toContain('12')
    expect(text).toContain('admin.purchaseRequests.status.quoting')
    expect(text).not.toContain(REQUEST_ID)
    expect(text).not.toContain(ITEM_ID)
    expect(text).not.toContain(PRODUCT_ID)
    expect(text).not.toContain('Quoting')
  })

  it('shows localized error state on forbidden', async () => {
    request.mockRejectedValue({ statusCode: 403, data: { error: { code: 'FORBIDDEN' } } })
    const { default: Page } = await import('@/app/pages/admin/purchase-requests/[id]/index.vue')
    const wrapper = mount(Page, { global: { mocks: { $t: (k: string) => k }, stubs: { AdminBreadcrumb: true, NuxtLink: { template: '<a><slot /></a>' }, AppEmptyState: true } } })
    await flush()
    expect(wrapper.text()).toContain('admin.common.errorLoadingData')
    expect(wrapper.text()).not.toContain(REQUEST_ID)
  })
})

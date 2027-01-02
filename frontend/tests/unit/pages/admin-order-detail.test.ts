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

const ORDER_ID = '11111111-1111-4111-8111-111111111111'
const MEMBER_ID = '22222222-2222-4222-8222-222222222222'
const UNIT_ID = '33333333-3333-4333-8333-333333333333'
const PRODUCT_ID = '44444444-4444-4444-8444-444444444444'
const ITEM_ID = '55555555-5555-4555-8555-555555555555'

globalScope.useRoute = () => ({
  path: `/admin/orders/${ORDER_ID}`,
  params: { id: ORDER_ID },
  query: {},
})

const request = vi.fn()
globalScope.useApi = () => ({ request })

const DETAIL_PAYLOAD = {
  order: {
    id: ORDER_ID,
    member_id: MEMBER_ID,
    unit_id: UNIT_ID,
    status: 'Open',
    payment_method: 'MutualCredit',
    total_amount_cents: 4800,
    created_at: '2027-01-02T11:43:47Z',
    updated_at: '2027-01-02T11:43:47Z',
    pickup_code: 'ABCD2345',
  },
  member: {
    id: MEMBER_ID,
    user_id: '99999999-9999-4999-8999-999999999999',
    unit_id: UNIT_ID,
    membership_number: 'M-001',
    status: 'Active',
    joined_at: '2026-01-15',
  },
  unit: {
    id: UNIT_ID,
    name: 'Unidade Central',
    city: 'Fortaleza',
    state: 'CE',
    status: 'Active',
  },
  member_name: 'Maria Silva',
  items: [
    {
      id: ITEM_ID,
      product_id: PRODUCT_ID,
      product_name: 'Arroz 5kg',
      quantity: 4,
      unit_price_cents: 1200,
      line_total_cents: 4800,
    },
  ],
}

async function flush() {
  await nextTick()
  await Promise.resolve()
  await nextTick()
  await Promise.resolve()
  await nextTick()
}

describe('admin order detail page', () => {
  beforeEach(() => {
    request.mockReset()
  })

  it('renders the aggregated order with resolved names and formatted values', async () => {
    request.mockResolvedValue(DETAIL_PAYLOAD)

    const { default: DetailPage } = await import('@/app/pages/admin/orders/[id]/index.vue')
    const wrapper = mount(DetailPage, {
      global: {
        mocks: { $t: (key: string) => key },
        stubs: { AdminBreadcrumb: true, NuxtLink: { template: '<a><slot /></a>' }, AppEmptyState: true },
      },
    })
    await flush()

    const text = wrapper.text()
    expect(text).toContain('Maria Silva')
    expect(text).toContain('M-001')
    expect(text).toContain('Unidade Central')
    expect(text).toContain('Fortaleza')
    expect(text).toContain('CE')
    expect(text).toContain('ABCD2345')
    expect(text).toContain('Arroz 5kg')
    expect(text).toContain('admin.orders.status.open')
    expect(text).toContain('admin.orders.paymentMethods.mutualCredit')
    expect(text).toContain('admin.members.status.active')

    for (const raw of [ORDER_ID, MEMBER_ID, UNIT_ID, PRODUCT_ID, ITEM_ID, 'Open', 'MutualCredit']) {
      expect(text).not.toContain(raw)
    }
  })

  it('shows a localized error state when the aggregate request is refused', async () => {
    request.mockRejectedValue({ statusCode: 403, data: { error: { code: 'FORBIDDEN' } } })

    const { default: DetailPage } = await import('@/app/pages/admin/orders/[id]/index.vue')
    const wrapper = mount(DetailPage, {
      global: {
        mocks: { $t: (key: string) => key },
        stubs: { AdminBreadcrumb: true, NuxtLink: { template: '<a><slot /></a>' }, AppEmptyState: true },
      },
    })
    await flush()

    const text = wrapper.text()
    expect(text).toContain('admin.common.errorLoadingData')
    expect(text).not.toContain(ORDER_ID)
  })
})

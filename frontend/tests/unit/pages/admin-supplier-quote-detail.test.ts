import { describe, expect, it, vi, beforeEach } from 'vitest'
import { defineComponent } from 'vue'
import { mount } from '@vue/test-utils'

// The page renders from the aggregate fetch, so the Vue reactivity must be
// real: the shared setup replaces the auto-imports with shims, not Vue itself.
vi.unmock('vue')

import { computed, nextTick, ref } from 'vue'

const globalScope = globalThis as any

globalScope.computed = computed
globalScope.ref = ref
globalScope.definePageMeta = () => {}

const QUOTE_ID = '5f6cae53-ad3a-4bb2-a617-8623cc39d6c5'
const SUPPLIER_ID = '26704765-e556-4ce6-8700-141298ceae92'
const REQUEST_ID = '772f6663-6b94-4a0e-861e-134133ab04e1'
const CREATOR_ID = '0cae2f30-2beb-4f2a-87c9-831efb902646'
const QUOTED_PRODUCT_ID = 'a72f0e8f-888a-44a2-a68d-7f668f3d1fc1'
const UNPRICED_PRODUCT_ID = '2b8a0a5e-8f7a-4f03-84be-2e6f4e5f0a11'
const REQUEST_ITEM_ID = '249101cc-7aec-4714-8bd7-ad6fc77fb11b'
const QUOTE_ITEM_ID = '8f4e9a4e-6a7c-4f2c-9d5a-2c6b0d6f7a22'

globalScope.useRoute = () => ({
  path: `/admin/supplier-quotes/${QUOTE_ID}`,
  params: { id: QUOTE_ID },
  query: {},
  fullPath: `/admin/supplier-quotes/${QUOTE_ID}`,
  matched: [],
})

const request = vi.fn()

globalScope.useApi = () => ({ request })

globalScope.useAsyncData = (
  _key: unknown,
  handler: () => Promise<unknown>,
  options: Record<string, any> = {},
) => {
  const data = ref<any>(options.default?.() ?? null)
  const pending = ref(true)
  const error = ref<unknown>(null)
  const run = async () => {
    try {
      data.value = await handler()
    } catch (failure) {
      error.value = failure
    } finally {
      pending.value = false
    }
  }
  void run()
  return { data, pending, error, refresh: run, execute: run }
}

globalScope.useApiAsyncData = (key: unknown, handler: () => Promise<unknown>) =>
  globalScope.useAsyncData(key, handler)

const DETAIL_PAYLOAD = {
  quote: {
    id: QUOTE_ID,
    purchase_request_id: REQUEST_ID,
    supplier_id: SUPPLIER_ID,
    status: 'Received',
    valid_until: '2027-12-31',
    created_at: '2027-01-02T11:43:47Z',
    updated_at: '2027-01-02T11:43:47Z',
  },
  supplier: {
    id: SUPPLIER_ID,
    name: 'King Group',
    document: '12345678000199',
    contact_email: 'claude.da@example.com',
    contact_phone: '+1 (687) 941-9904',
    status: 'Active',
    created_at: '2027-01-02T11:43:47Z',
    updated_at: '2027-01-02T11:43:47Z',
  },
  purchase_request: {
    id: REQUEST_ID,
    created_by: CREATOR_ID,
    status: 'Quoting',
    created_at: '2027-01-02T11:43:47Z',
    updated_at: '2027-01-02T11:43:47Z',
  },
  requester_name: 'Admin User',
  items: [
    {
      purchase_request_item_id: REQUEST_ITEM_ID,
      quote_item_id: QUOTE_ITEM_ID,
      product_id: QUOTED_PRODUCT_ID,
      product_name: 'Quoted Product',
      unit_of_measure: 'Unit',
      requested_quantity: 20,
      unit_price_cents: 2400,
      line_total_cents: 48000,
    },
    {
      purchase_request_item_id: 'd1a0c2c0-4b4f-4d8f-9a7e-2a6c8d0e1f33',
      quote_item_id: null,
      product_id: UNPRICED_PRODUCT_ID,
      product_name: 'Unpriced Product',
      unit_of_measure: 'Kg',
      requested_quantity: 5,
      unit_price_cents: null,
      line_total_cents: null,
    },
  ],
  quoted_total_cents: 48000,
}

async function flush() {
  await nextTick()
  await new Promise((resolve) => setTimeout(resolve, 0))
  await nextTick()
}

describe('the supplier quote detail page', () => {
  beforeEach(() => {
    request.mockReset()
    request.mockResolvedValue(DETAIL_PAYLOAD)
  })

  it('shows the supplier, purchase request and priced items from the aggregate detail', async () => {
    const { default: DetailPage } = await import(
      '@/app/pages/admin/supplier-quotes/[id]/index.vue'
    )

    const Harness = defineComponent({
      components: { DetailPage },
      template:
        '<Suspense><DetailPage /><template #fallback>loading</template></Suspense>',
    })

    const wrapper = mount(Harness, {
      global: {
        mocks: { $t: (key: string) => key },
        stubs: {
          AdminBreadcrumb: true,
          NuxtLink: true,
        },
      },
    })
    await flush()
    await flush()

    expect(request).toHaveBeenCalledTimes(1)
    expect(request.mock.calls[0]?.[0]).toBe(
      `/admin/supplier-quotes/${QUOTE_ID}/detail`,
    )

    const text = wrapper.text()

    expect(text).toContain('King Group')
    expect(text).toContain('12345678000199')
    expect(text).toContain('claude.da@example.com')
    expect(text).toContain('+1 (687) 941-9904')
    expect(text).toContain('Admin User')
    expect(text).toContain('admin.supplierQuotes.status.received')
    expect(text).toContain('admin.purchaseRequests.status.quoting')
    expect(text).toContain('admin.supplierQuotes.detail.fields.status')
    expect(text).toContain('admin.supplierQuotes.detail.fields.validUntil')
    expect(text).toContain('31/12/2027')

    expect(text).toContain('Quoted Product')
    expect(text).toContain('Unpriced Product')
    expect(text).toContain('portal.catalog.units.Unit')
    expect(text).toContain('portal.catalog.units.Kg')
    expect(text).toContain('24,00')
    expect(text).toContain('480,00')
    expect(text).toContain('admin.supplierQuotes.detail.items.missingPrice')
    expect(text).toContain(
      'admin.supplierQuotes.detail.items.missingPriceNotice',
    )

    for (const raw of [
      QUOTE_ID,
      SUPPLIER_ID,
      REQUEST_ID,
      CREATOR_ID,
      QUOTED_PRODUCT_ID,
      UNPRICED_PRODUCT_ID,
      REQUEST_ITEM_ID,
      QUOTE_ITEM_ID,
      'Received',
      'Quoting',
    ]) {
      expect(text).not.toContain(raw)
    }
  })

  it('shows a localized error state when the aggregate request is refused', async () => {
    request.mockRejectedValue({
      statusCode: 403,
      data: { error: { code: 'FORBIDDEN' } },
    })

    const { default: DetailPage } = await import(
      '@/app/pages/admin/supplier-quotes/[id]/index.vue'
    )
    const wrapper = mount(DetailPage, {
      global: {
        mocks: { $t: (key: string) => key },
        stubs: {
          AdminBreadcrumb: true,
          NuxtLink: true,
        },
      },
    })
    await flush()
    await flush()

    const text = wrapper.text()
    expect(text).toContain('admin.common.errorLoadingData')
    expect(text).toContain('authorization.denied')
    expect(text).not.toContain(QUOTE_ID)
  })
})

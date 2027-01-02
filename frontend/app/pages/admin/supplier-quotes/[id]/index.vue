<template>
  <section class="space-y-6">
    <AdminBreadcrumb :items="breadcrumbItems" />

    <div class="rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5">
      <div class="flex flex-col gap-4 lg:flex-row lg:items-end lg:justify-between">
        <div>
          <div class="mb-3 inline-flex items-center gap-2 rounded-field bg-primary/10 px-3 py-1 text-xs font-semibold uppercase tracking-[0.22em] text-primary">
            <span class="icon-[tabler--file-dollar] size-4"></span>
            <span>{{ $t('admin.supplierQuotes.title') }}</span>
          </div>
          <h1 class="text-3xl font-semibold tracking-tight text-base-content">
            {{ pageTitle }}
          </h1>
          <p class="mt-2 max-w-3xl text-sm leading-relaxed text-base-content/60">
            {{ $t('admin.supplierQuotes.detail.description') }}
          </p>
        </div>

        <div class="flex flex-wrap gap-2">
          <NuxtLink :to="localePath('/admin/supplier-quotes')" class="btn btn-ghost" :prefetch="false">
            <span class="icon-[tabler--arrow-left] size-4.5"></span>
            {{ $t('admin.common.back') }}
          </NuxtLink>
        </div>
      </div>
    </div>

    <div v-if="pending" class="rounded-box border border-base-content/10 bg-base-100 p-12 shadow-md">
      <div class="flex flex-col items-center justify-center gap-4 text-base-content/55">
        <span class="icon-[tabler--loader-2] size-10 animate-spin"></span>
        <p>{{ $t('admin.common.loadingData') }}</p>
      </div>
    </div>

    <div v-else-if="error" class="rounded-box border border-error/20 bg-error/10 p-6">
      <div class="flex items-start gap-3 text-base-content">
        <span class="icon-[tabler--alert-circle] mt-0.5 size-6 shrink-0 text-error"></span>
        <div>
          <p class="font-semibold">{{ $t('admin.common.errorLoadingData') }}</p>
          <p class="text-sm">{{ error }}</p>
        </div>
      </div>
      <button class="btn btn-soft mt-4" @click="refresh()">{{ $t('admin.common.tryAgain') }}</button>
    </div>

    <div v-else-if="!detail" class="rounded-box border border-base-content/10 bg-base-100 p-12 shadow-md">
      <AppEmptyState
        :title="$t('admin.common.notFound')"
        :description="$t('admin.common.notFoundDescription')"
      >
        <template #action>
          <NuxtLink :to="localePath('/admin/supplier-quotes')" class="btn btn-primary">
            {{ $t('admin.common.back') }}
          </NuxtLink>
        </template>
      </AppEmptyState>
    </div>

    <template v-else>
      <div class="rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5">
        <h2 class="text-lg font-semibold text-base-content">
          {{ $t('admin.supplierQuotes.detail.sections.quote') }}
        </h2>
        <div class="mt-4 grid gap-6 md:grid-cols-3">
          <div>
            <p class="text-sm font-semibold text-base-content/70">
              {{ $t('admin.supplierQuotes.detail.fields.status') }}
            </p>
            <p class="mt-1">
              <span class="badge badge-soft text-xs" :class="quoteStatus.badgeClass">
                {{ quoteStatus.label }}
              </span>
            </p>
          </div>
          <div>
            <p class="text-sm font-semibold text-base-content/70">
              {{ $t('admin.supplierQuotes.detail.fields.validUntil') }}
            </p>
            <p class="mt-1 text-base-content">{{ displayDate(detail.quote.valid_until) }}</p>
          </div>
          <div>
            <p class="text-sm font-semibold text-base-content/70">
              {{ $t('admin.supplierQuotes.detail.fields.createdAt') }}
            </p>
            <p class="mt-1 text-base-content">{{ displayDateTime(detail.quote.created_at) }}</p>
          </div>
        </div>
      </div>

      <div class="grid gap-6 lg:grid-cols-2">
        <div class="rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5">
          <h2 class="text-lg font-semibold text-base-content">
            {{ $t('admin.supplierQuotes.detail.sections.supplier') }}
          </h2>
          <div class="mt-4 grid gap-4 sm:grid-cols-2">
            <div class="sm:col-span-2">
              <p class="text-sm font-semibold text-base-content/70">
                {{ $t('admin.supplierQuotes.detail.fields.supplierName') }}
              </p>
              <p class="mt-1 text-base-content">{{ detail.supplier.name }}</p>
            </div>
            <div>
              <p class="text-sm font-semibold text-base-content/70">
                {{ $t('admin.supplierQuotes.detail.fields.document') }}
              </p>
              <p class="mt-1 text-base-content">{{ displayText(detail.supplier.document) }}</p>
            </div>
            <div>
              <p class="text-sm font-semibold text-base-content/70">
                {{ $t('admin.supplierQuotes.detail.fields.phone') }}
              </p>
              <p class="mt-1 text-base-content">{{ displayText(detail.supplier.contact_phone) }}</p>
            </div>
            <div class="sm:col-span-2">
              <p class="text-sm font-semibold text-base-content/70">
                {{ $t('admin.supplierQuotes.detail.fields.email') }}
              </p>
              <p class="mt-1 break-all text-base-content">{{ displayText(detail.supplier.contact_email) }}</p>
            </div>
          </div>
        </div>

        <div class="rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5">
          <h2 class="text-lg font-semibold text-base-content">
            {{ $t('admin.supplierQuotes.detail.sections.purchaseRequest') }}
          </h2>
          <div class="mt-4 grid gap-4 sm:grid-cols-2">
            <div>
              <p class="text-sm font-semibold text-base-content/70">
                {{ $t('admin.supplierQuotes.detail.fields.requestStatus') }}
              </p>
              <p class="mt-1">
                <span class="badge badge-soft text-xs" :class="requestStatus.badgeClass">
                  {{ requestStatus.label }}
                </span>
              </p>
            </div>
            <div>
              <p class="text-sm font-semibold text-base-content/70">
                {{ $t('admin.supplierQuotes.detail.fields.requestCreatedAt') }}
              </p>
              <p class="mt-1 text-base-content">
                {{ displayDateTime(detail.purchase_request.created_at) }}
              </p>
            </div>
            <div class="sm:col-span-2">
              <p class="text-sm font-semibold text-base-content/70">
                {{ $t('admin.supplierQuotes.detail.fields.requester') }}
              </p>
              <p class="mt-1 text-base-content">{{ displayText(detail.requester_name) }}</p>
            </div>
          </div>
        </div>
      </div>

      <div class="rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5">
        <h2 class="text-lg font-semibold text-base-content">
          {{ $t('admin.supplierQuotes.detail.sections.items') }}
        </h2>

        <div
          v-if="missingPriceCount > 0"
          role="status"
          class="mt-4 flex items-start gap-3 rounded-box border border-warning/30 bg-warning/10 p-4 text-sm"
        >
          <span class="icon-[tabler--alert-triangle] mt-0.5 size-5 shrink-0 text-warning"></span>
          <p>
            {{ $t('admin.supplierQuotes.detail.items.missingPriceNotice', { count: missingPriceCount }) }}
          </p>
        </div>

        <p v-if="detail.items.length === 0" class="mt-4 text-sm text-base-content/60">
          {{ $t('admin.supplierQuotes.detail.items.empty') }}
        </p>

        <div v-else class="mt-4 overflow-x-auto">
          <table class="table table-sm">
            <thead>
              <tr>
                <th>{{ $t('admin.supplierQuotes.detail.items.product') }}</th>
                <th>{{ $t('admin.supplierQuotes.detail.items.unit') }}</th>
                <th class="text-right">{{ $t('admin.supplierQuotes.detail.items.requestedQuantity') }}</th>
                <th class="text-right">{{ $t('admin.supplierQuotes.detail.items.unitPrice') }}</th>
                <th class="text-right">{{ $t('admin.supplierQuotes.detail.items.lineTotal') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="item in detail.items" :key="item.purchase_request_item_id">
                <td class="font-medium">
                  {{ item.product_name || $t('portal.orders.detail.productFallback') }}
                </td>
                <td>{{ $t(unitLabelKey(item.unit_of_measure)) }}</td>
                <td class="text-right">{{ item.requested_quantity }}</td>
                <td class="text-right">
                  <span
                    v-if="item.unit_price_cents === null"
                    class="badge badge-soft badge-warning text-xs"
                  >
                    {{ $t('admin.supplierQuotes.detail.items.missingPrice') }}
                  </span>
                  <span v-else>{{ formatCentsBRL(item.unit_price_cents) }}</span>
                </td>
                <td class="text-right">
                  <span v-if="item.line_total_cents === null">
                    {{ $t('admin.common.emptyValue') }}
                  </span>
                  <span v-else>{{ formatCentsBRL(item.line_total_cents) }}</span>
                </td>
              </tr>
            </tbody>
            <tfoot>
              <tr>
                <th colspan="4" class="text-right">
                  {{ $t('admin.supplierQuotes.detail.fields.quotedTotal') }}
                </th>
                <th class="text-right">{{ formatCentsBRL(detail.quoted_total_cents) }}</th>
              </tr>
            </tfoot>
          </table>
        </div>
      </div>
    </template>
  </section>
</template>

<script setup lang="ts">
import AppEmptyState from '~/components/admin/AppEmptyState.vue'

// Unique component name: NuxtPage collects keepalive page names globally, so
// two pages sharing the inferred filename name break KeepAlive routing.
defineOptions({ name: 'AdminSupplierQuoteDetailPage' })

import { mapAdminError } from '~/utils/admin-errors'
import { formatCentsBRL } from '~/utils/format-money'
import { formatDateTime, formatUtcDate } from '~/utils/format-date'
import { unitLabelKey } from '~/utils/catalog'

definePageMeta({
  layout: 'admin',
})

interface SupplierQuoteDetailItem {
  purchase_request_item_id: string
  quote_item_id: string | null
  product_id: string
  product_name: string
  unit_of_measure: string
  requested_quantity: number
  unit_price_cents: number | null
  line_total_cents: number | null
}

interface SupplierQuoteDetail {
  quote: {
    id: string
    status: string
    valid_until: string | null
    created_at: string
  }
  supplier: {
    id: string
    name: string
    document: string | null
    contact_email: string | null
    contact_phone: string | null
  }
  purchase_request: {
    id: string
    status: string
    created_at: string
  }
  requester_name: string | null
  items: SupplierQuoteDetailItem[]
  quoted_total_cents: number
}

interface StatusDisplay {
  label: string
  badgeClass: string
}

const QUOTE_STATUS_KEYS: Record<string, string> = {
  Requested: 'admin.supplierQuotes.status.requested',
  Received: 'admin.supplierQuotes.status.received',
  Accepted: 'admin.supplierQuotes.status.accepted',
  Rejected: 'admin.supplierQuotes.status.rejected',
}

const QUOTE_STATUS_CLASSES: Record<string, string> = {
  Requested: 'badge-info',
  Received: 'badge-info',
  Accepted: 'badge-success',
  Rejected: 'badge-error',
}

const REQUEST_STATUS_KEYS: Record<string, string> = {
  Draft: 'admin.purchaseRequests.status.draft',
  Quoting: 'admin.purchaseRequests.status.quoting',
  Awarded: 'admin.purchaseRequests.status.awarded',
  Received: 'admin.purchaseRequests.status.received',
  Cancelled: 'admin.purchaseRequests.status.cancelled',
}

const REQUEST_STATUS_CLASSES: Record<string, string> = {
  Draft: 'badge-neutral',
  Quoting: 'badge-info',
  Awarded: 'badge-success',
  Received: 'badge-success',
  Cancelled: 'badge-error',
}

const { t } = useI18n()
const localePath = useLocalePath()
const route = useRoute()
const api = useApi()

const itemId = computed<string | null>(() => {
  const raw = route.params.id
  if (raw === undefined || raw === null) return null
  const value = String(raw)
  return value === '' || value === 'undefined' ? null : value
})

const {
  data,
  pending,
  error: rawError,
  refresh: refreshData,
} = useApiAsyncData<SupplierQuoteDetail | null>(
  () => `admin-supplier-quotes-detail-${itemId.value ?? 'none'}`,
  async () => {
    if (!itemId.value) return null
    return await api.request<SupplierQuoteDetail>(
      `/admin/supplier-quotes/${itemId.value}/detail`,
      { method: 'GET' },
    )
  },
)

const detail = computed<SupplierQuoteDetail | null>(() => data.value ?? null)
const error = computed(() => (rawError.value ? mapAdminError(rawError.value, t) : ''))

const pageTitle = computed(
  () => detail.value?.supplier.name || t('admin.supplierQuotes.detail.title'),
)

const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin/dashboard') },
  { label: t('admin.supplierQuotes.title'), to: localePath('/admin/supplier-quotes') },
  { label: detail.value?.supplier.name || t('admin.common.details') },
])

function resolveStatus(
  value: string | null | undefined,
  keys: Record<string, string>,
  classes: Record<string, string>,
): StatusDisplay {
  if (!value) {
    return { label: t('admin.common.emptyValue'), badgeClass: 'badge-neutral' }
  }
  const key = keys[value]
  return {
    label: t(key ?? 'admin.statusLabels.unknown'),
    badgeClass: classes[value] ?? 'badge-neutral',
  }
}

const quoteStatus = computed(() =>
  resolveStatus(detail.value?.quote.status, QUOTE_STATUS_KEYS, QUOTE_STATUS_CLASSES),
)

const requestStatus = computed(() =>
  resolveStatus(
    detail.value?.purchase_request.status,
    REQUEST_STATUS_KEYS,
    REQUEST_STATUS_CLASSES,
  ),
)

const missingPriceCount = computed(
  () =>
    detail.value?.items.filter(
      (item) => item.unit_price_cents === null || item.line_total_cents === null,
    ).length ?? 0,
)

function displayText(value: string | null | undefined): string {
  if (!value || value.trim() === '') return t('admin.common.emptyValue')
  return value
}

function displayDate(value: string | null | undefined): string {
  if (!value) return t('admin.common.emptyValue')
  return formatUtcDate(value) || t('admin.common.emptyValue')
}

function displayDateTime(value: string | null | undefined): string {
  if (!value) return t('admin.common.emptyValue')
  return formatDateTime(value) || t('admin.common.emptyValue')
}

async function refresh() {
  if (itemId.value) await refreshData()
}
</script>

<template>
  <section class="space-y-6">
    <AdminBreadcrumb :items="breadcrumbItems" />

    <div class="rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5">
      <div class="flex flex-col gap-4 lg:flex-row lg:items-end lg:justify-between">
        <div>
          <div class="mb-3 inline-flex items-center gap-2 rounded-field bg-primary/10 px-3 py-1 text-xs font-semibold uppercase tracking-[0.22em] text-primary">
            <span class="icon-[tabler--clipboard-list] size-4"></span>
            <span>{{ $t('admin.purchaseRequests.title') }}</span>
          </div>
          <h1 class="text-3xl font-semibold tracking-tight text-base-content">
            {{ $t('admin.purchaseRequests.detail.title') }}
          </h1>
          <p v-if="detail" class="mt-2 max-w-3xl text-sm leading-relaxed text-base-content/60">
            {{ formatDateTime(detail.request.created_at) }}
          </p>
        </div>

        <div class="flex flex-wrap gap-2">
          <NuxtLink :to="localePath('/admin/purchase-requests')" class="btn btn-ghost" :prefetch="false">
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
          <NuxtLink :to="localePath('/admin/purchase-requests')" class="btn btn-primary">
            {{ $t('admin.common.back') }}
          </NuxtLink>
        </template>
      </AppEmptyState>
    </div>

    <template v-else>
      <div class="grid gap-6 xl:grid-cols-2">
        <section class="rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5">
          <div class="mb-5 flex items-center justify-between gap-4">
            <div>
              <p class="text-xs font-semibold uppercase tracking-[0.18em] text-base-content/45">{{ $t('admin.purchaseRequests.detail.section') }}</p>
              <h2 class="mt-1 text-lg font-semibold text-base-content">{{ $t('admin.purchaseRequests.detail.section') }}</h2>
            </div>
            <span class="badge" :class="statusBadge(detail.request.status)">{{ statusLabel(detail.request.status) }}</span>
          </div>

          <dl class="space-y-4">
            <div class="flex items-start justify-between gap-4 border-b border-base-content/8 pb-4">
              <dt class="text-sm text-base-content/55">{{ $t('admin.purchaseRequests.detail.labels.requester') }}</dt>
              <dd class="text-right text-sm font-medium text-base-content">{{ detail.requester_name || $t('admin.common.emptyValue') }}</dd>
            </div>
            <div class="flex items-start justify-between gap-4 border-b border-base-content/8 pb-4">
              <dt class="text-sm text-base-content/55">{{ $t('admin.purchaseRequests.detail.labels.createdAt') }}</dt>
              <dd class="text-right text-sm font-medium text-base-content">{{ formatDateTime(detail.request.created_at) }}</dd>
            </div>
            <div class="flex items-start justify-between gap-4">
              <dt class="text-sm text-base-content/55">{{ $t('admin.purchaseRequests.detail.labels.updatedAt') }}</dt>
              <dd class="text-right text-sm font-medium text-base-content">{{ formatDateTime(detail.request.updated_at) }}</dd>
            </div>
          </dl>
        </section>
      </div>

      <section class="rounded-box border border-base-content/10 bg-base-100 shadow-md shadow-base-content/5">
        <div class="flex flex-col gap-3 border-b border-base-content/10 px-6 py-5 sm:flex-row sm:items-end sm:justify-between">
          <div>
            <p class="text-xs font-semibold uppercase tracking-[0.18em] text-base-content/45">{{ $t('admin.purchaseRequests.detail.itemsSection') }}</p>
            <h2 class="mt-1 text-lg font-semibold text-base-content">{{ $t('admin.purchaseRequests.detail.itemsSection') }}</h2>
            <p class="mt-1 text-sm text-base-content/55">{{ $t('admin.purchaseRequests.detail.itemCountLabel') }}: {{ detail.items.length }}</p>
          </div>
        </div>

        <div v-if="detail.items.length === 0" class="px-6 py-10">
          <AppEmptyState
            :title="$t('admin.common.noRecords')"
            :description="$t('admin.purchaseRequests.detail.emptyItems')"
          />
        </div>

        <div v-else class="overflow-x-auto">
          <table class="table">
            <thead>
              <tr>
                <th>{{ $t('admin.purchaseRequests.detail.itemColumns.product') }}</th>
                <th class="text-right">{{ $t('admin.purchaseRequests.detail.itemColumns.quantity') }}</th>
                <th>{{ $t('admin.purchaseRequests.detail.itemColumns.unit') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="item in detail.items" :key="item.purchase_request_item_id">
                <td class="font-medium text-base-content">{{ item.product_name || $t('portal.orders.detail.productFallback') }}</td>
                <td class="text-right">{{ item.requested_quantity }}</td>
                <td>{{ unitLabel(item.unit_of_measure) }}</td>
              </tr>
            </tbody>
          </table>
        </div>
      </section>
    </template>
  </section>
</template>

<script setup lang="ts">
import AppEmptyState from '~/components/admin/AppEmptyState.vue'
import { mapAdminError } from '~/utils/admin-errors'
import { formatDateTime } from '~/utils/format-date'
import { unitLabelKey } from '~/utils/catalog'

defineOptions({ name: 'AdminPurchaseRequestDetailPage' })
definePageMeta({ layout: 'admin' })

interface PurchaseRequestRecord {
  id: string
  created_by: string
  status: string
  created_at: string
  updated_at: string
}

interface PurchaseRequestDetailItem {
  purchase_request_item_id: string
  product_id: string
  product_name: string
  unit_of_measure: string
  requested_quantity: number
}

interface PurchaseRequestDetailResponse {
  request: PurchaseRequestRecord
  requester_name: string | null
  items: PurchaseRequestDetailItem[]
}

const STATUS_KEYS: Record<string, string> = {
  Draft: 'admin.purchaseRequests.status.draft',
  Quoting: 'admin.purchaseRequests.status.quoting',
  Awarded: 'admin.purchaseRequests.status.awarded',
  Received: 'admin.purchaseRequests.status.received',
  Cancelled: 'admin.purchaseRequests.status.cancelled',
}

const STATUS_CLASSES: Record<string, string> = {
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
  const value = Array.isArray(raw) ? raw[0] : raw
  const normalized = String(value ?? '').trim()
  return normalized.length > 0 ? normalized : null
})

const detail = ref<PurchaseRequestDetailResponse | null>(null)
const pending = ref(true)
const error = ref<string | null>(null)

const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin') },
  { label: t('admin.purchaseRequests.title'), to: localePath('/admin/purchase-requests') },
  { label: t('admin.purchaseRequests.detail.title') },
])

function statusLabel(status: string): string {
  const key = STATUS_KEYS[status]
  return key ? t(key) : t('admin.statusLabels.unknown')
}

function statusBadge(status: string): string {
  return STATUS_CLASSES[status] ?? 'badge-neutral'
}

function unitLabel(unit: string): string {
  const key = unitLabelKey(unit)
  return key ? t(key) : unit
}

async function loadDetail() {
  if (!itemId.value) {
    error.value = t('admin.common.invalidId')
    pending.value = false
    return
  }
  pending.value = true
  error.value = null
  try {
    detail.value = await api.request<PurchaseRequestDetailResponse>(`/admin/purchase-requests/${encodeURIComponent(itemId.value)}/detail`, {
      method: 'GET',
    })
  } catch (err) {
    error.value = mapAdminError(err, t)
  } finally {
    pending.value = false
  }
}

async function refresh() {
  await loadDetail()
}

onMounted(() => {
  void loadDetail()
})
</script>

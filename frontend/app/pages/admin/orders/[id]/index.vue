<template>
  <section class="space-y-6">
    <AdminBreadcrumb :items="breadcrumbItems" />

    <div class="rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5">
      <div class="flex flex-col gap-4 lg:flex-row lg:items-end lg:justify-between">
        <div>
          <div class="mb-3 inline-flex items-center gap-2 rounded-field bg-primary/10 px-3 py-1 text-xs font-semibold uppercase tracking-[0.22em] text-primary">
            <span class="icon-[tabler--shopping-cart] size-4"></span>
            <span>{{ $t('admin.orders.title') }}</span>
          </div>
          <h1 class="text-3xl font-semibold tracking-tight text-base-content">
            {{ pageTitle }}
          </h1>
          <p v-if="detail" class="mt-2 max-w-3xl text-sm leading-relaxed text-base-content/60">
            {{ formatDateTime(detail.order.created_at) }}
          </p>
        </div>

        <div class="flex flex-wrap gap-2">
          <NuxtLink :to="localePath('/admin/orders')" class="btn btn-ghost" :prefetch="false">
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
          <NuxtLink :to="localePath('/admin/orders')" class="btn btn-primary">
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
              <p class="text-xs font-semibold uppercase tracking-[0.18em] text-base-content/45">{{ $t('admin.orders.detail.section') }}</p>
              <h2 class="mt-1 text-lg font-semibold text-base-content">{{ $t('admin.orders.detail.section') }}</h2>
            </div>
            <span class="badge" :class="statusBadge(detail.order.status)">
              {{ statusLabel(detail.order.status) }}
            </span>
          </div>

          <dl class="space-y-4">
            <div class="flex items-start justify-between gap-4 border-b border-base-content/8 pb-4">
              <dt class="text-sm text-base-content/55">{{ $t('admin.orders.detail.labels.paymentMethod') }}</dt>
              <dd class="text-right text-sm font-medium text-base-content">{{ paymentLabel(detail.order.payment_method) }}</dd>
            </div>
            <div class="flex items-start justify-between gap-4 border-b border-base-content/8 pb-4">
              <dt class="text-sm text-base-content/55">{{ $t('admin.orders.detail.labels.total') }}</dt>
              <dd class="text-right text-sm font-semibold text-base-content">{{ formatCentsBRL(detail.order.total_amount_cents) }}</dd>
            </div>
            <div class="flex items-start justify-between gap-4 border-b border-base-content/8 pb-4">
              <dt class="text-sm text-base-content/55">{{ $t('admin.orders.detail.labels.pickupCode') }}</dt>
              <dd class="text-right font-mono text-sm font-medium text-base-content">{{ detail.order.pickup_code }}</dd>
            </div>
            <div class="flex items-start justify-between gap-4 border-b border-base-content/8 pb-4">
              <dt class="text-sm text-base-content/55">{{ $t('admin.orders.detail.labels.createdAt') }}</dt>
              <dd class="text-right text-sm font-medium text-base-content">{{ formatDateTime(detail.order.created_at) }}</dd>
            </div>
            <div class="flex items-start justify-between gap-4">
              <dt class="text-sm text-base-content/55">{{ $t('admin.orders.detail.labels.updatedAt') }}</dt>
              <dd class="text-right text-sm font-medium text-base-content">{{ formatDateTime(detail.order.updated_at) }}</dd>
            </div>
          </dl>
        </section>

        <section class="rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5">
          <div class="mb-5">
            <p class="text-xs font-semibold uppercase tracking-[0.18em] text-base-content/45">{{ $t('admin.orders.detail.memberSection') }}</p>
            <h2 class="mt-1 text-lg font-semibold text-base-content">{{ memberName }}</h2>
          </div>

          <dl class="space-y-4">
            <div class="flex items-start justify-between gap-4 border-b border-base-content/8 pb-4">
              <dt class="text-sm text-base-content/55">{{ $t('admin.orders.detail.labels.membershipNumber') }}</dt>
              <dd class="text-right text-sm font-medium text-base-content">{{ detail.member.membership_number }}</dd>
            </div>
            <div class="flex items-start justify-between gap-4 border-b border-base-content/8 pb-4">
              <dt class="text-sm text-base-content/55">{{ $t('admin.orders.detail.labels.memberStatus') }}</dt>
              <dd class="text-right">
                <span class="badge" :class="memberStatusBadge(detail.member.status)">{{ memberStatusLabel(detail.member.status) }}</span>
              </dd>
            </div>
            <div class="flex items-start justify-between gap-4">
              <dt class="text-sm text-base-content/55">{{ $t('admin.orders.detail.labels.joinedAt') }}</dt>
              <dd class="text-right text-sm font-medium text-base-content">{{ formatDateOnly(detail.member.joined_at) }}</dd>
            </div>
          </dl>
        </section>
      </div>

      <section class="rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5">
        <div class="mb-5">
          <p class="text-xs font-semibold uppercase tracking-[0.18em] text-base-content/45">{{ $t('admin.orders.detail.unitSection') }}</p>
          <h2 class="mt-1 text-lg font-semibold text-base-content">{{ detail.unit.name }}</h2>
        </div>
        <dl class="grid gap-4 sm:grid-cols-3">
          <div>
            <dt class="text-sm text-base-content/55">{{ $t('admin.orders.detail.labels.city') }}</dt>
            <dd class="mt-1 text-sm font-medium text-base-content">{{ detail.unit.city }}</dd>
          </div>
          <div>
            <dt class="text-sm text-base-content/55">{{ $t('admin.orders.detail.labels.state') }}</dt>
            <dd class="mt-1 text-sm font-medium text-base-content">{{ detail.unit.state }}</dd>
          </div>
          <div>
            <dt class="text-sm text-base-content/55">{{ $t('admin.orders.detail.labels.unitStatus') }}</dt>
            <dd class="mt-1 text-sm font-medium text-base-content">{{ unitStatusLabel(detail.unit.status) }}</dd>
          </div>
        </dl>
      </section>

      <section class="rounded-box border border-base-content/10 bg-base-100 shadow-md shadow-base-content/5">
        <div class="flex flex-col gap-3 border-b border-base-content/10 px-6 py-5 sm:flex-row sm:items-end sm:justify-between">
          <div>
            <p class="text-xs font-semibold uppercase tracking-[0.18em] text-base-content/45">{{ $t('admin.orders.detail.itemsSection') }}</p>
            <h2 class="mt-1 text-lg font-semibold text-base-content">{{ $t('admin.orders.detail.itemsSection') }}</h2>
            <p class="mt-1 text-sm text-base-content/55">{{ $t('admin.orders.detail.itemCountLabel') }}: {{ detail.items.length }}</p>
          </div>
          <div class="text-left sm:text-right">
            <p class="text-xs font-semibold uppercase tracking-[0.18em] text-base-content/45">{{ $t('admin.orders.detail.totalLabel') }}</p>
            <p class="mt-1 text-2xl font-semibold text-base-content">{{ formatCentsBRL(detail.order.total_amount_cents) }}</p>
          </div>
        </div>

        <div v-if="detail.items.length === 0" class="px-6 py-10">
          <AppEmptyState
            :title="$t('admin.common.notFound')"
            :description="$t('admin.orders.detail.emptyItems')"
          />
        </div>

        <div v-else class="overflow-x-auto">
          <table class="table">
            <thead>
              <tr>
                <th>{{ $t('admin.orders.detail.itemColumns.product') }}</th>
                <th class="text-right">{{ $t('admin.orders.detail.itemColumns.quantity') }}</th>
                <th class="text-right">{{ $t('admin.orders.detail.itemColumns.unitPrice') }}</th>
                <th class="text-right">{{ $t('admin.orders.detail.itemColumns.lineTotal') }}</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="item in detail.items" :key="item.id">
                <td class="font-medium text-base-content">{{ item.product_name || $t('portal.orders.detail.productFallback') }}</td>
                <td class="text-right">{{ item.quantity }}</td>
                <td class="text-right">{{ formatCentsBRL(item.unit_price_cents) }}</td>
                <td class="text-right font-medium text-base-content">{{ formatCentsBRL(item.line_total_cents) }}</td>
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
import { formatCentsBRL } from '~/utils/format-money'
import { formatDateTime, formatUtcDate } from '~/utils/format-date'

defineOptions({ name: 'AdminOrderDetailPage' })

definePageMeta({
  layout: 'admin',
})

interface OrderRecord {
  id: string
  member_id: string
  unit_id: string
  status: string
  payment_method: string
  total_amount_cents: number
  created_at: string
  updated_at: string
  pickup_code: string
}

interface MemberRecord {
  id: string
  user_id: string
  unit_id: string
  membership_number: string
  status: string
  joined_at: string | null
}

interface UnitRecord {
  id: string
  name: string
  city: string
  state: string
  status: string
}

interface OrderItemDetail {
  id: string
  product_id: string
  product_name: string
  quantity: number
  unit_price_cents: number
  line_total_cents: number
}

interface OrderDetailResponse {
  order: OrderRecord
  member: MemberRecord
  unit: UnitRecord
  member_name: string | null
  items: OrderItemDetail[]
}

const STATUS_KEYS: Record<string, string> = {
  Open: 'admin.orders.status.open',
  Confirmed: 'admin.orders.status.confirmed',
  PickedUp: 'admin.orders.status.pickedUp',
  Cancelled: 'admin.orders.status.cancelled',
}

const STATUS_CLASSES: Record<string, string> = {
  Open: 'badge-warning',
  Confirmed: 'badge-info',
  PickedUp: 'badge-success',
  Cancelled: 'badge-error',
}

const PAYMENT_KEYS: Record<string, string> = {
  Upfront: 'admin.orders.paymentMethods.upfront',
  MutualCredit: 'admin.orders.paymentMethods.mutualCredit',
  Pix: 'admin.orders.paymentMethods.pix',
}

const MEMBER_STATUS_KEYS: Record<string, string> = {
  Pending: 'admin.members.status.pending',
  Active: 'admin.members.status.active',
  Delinquent: 'admin.members.status.delinquent',
  Suspended: 'admin.members.status.suspended',
  Terminated: 'admin.members.status.terminated',
}

const MEMBER_STATUS_CLASSES: Record<string, string> = {
  Pending: 'badge-warning',
  Active: 'badge-success',
  Delinquent: 'badge-warning',
  Suspended: 'badge-error',
  Terminated: 'badge-neutral',
}

const UNIT_STATUS_KEYS: Record<string, string> = {
  Active: 'admin.statusLabels.active',
  Inactive: 'admin.statusLabels.inactive',
}

const { t, te } = useI18n()
const localePath = useLocalePath()
const route = useRoute()
const api = useApi()

const itemId = computed<string | null>(() => {
  const raw = route.params.id
  if (raw === undefined || raw === null) return null
  const value = Array.isArray(raw) ? raw[0] : raw
  if (value === undefined || value === null) return null
  const normalized = String(value).trim()
  return normalized.length > 0 ? normalized : null
})

const detail = ref<OrderDetailResponse | null>(null)
const pending = ref(true)
const error = ref<string | null>(null)

const pageTitle = computed(() => {
  if (detail.value?.order.pickup_code) {
    return `${t('admin.orders.detail.title')} · ${detail.value.order.pickup_code}`
  }
  return t('admin.orders.detail.title')
})

const memberName = computed(() => {
  const name = detail.value?.member_name?.trim()
  if (name) return name
  return detail.value?.member.membership_number || t('admin.common.emptyValue')
})

const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin') },
  { label: t('admin.orders.title'), to: localePath('/admin/orders') },
  { label: pageTitle.value },
])

function statusLabel(status: string): string {
  const key = STATUS_KEYS[status]
  return key ? t(key) : t('admin.statusLabels.unknown')
}

function statusBadge(status: string): string {
  return STATUS_CLASSES[status] ?? 'badge-neutral'
}

function paymentLabel(method: string): string {
  const key = PAYMENT_KEYS[method]
  return key ? t(key) : method
}

function memberStatusLabel(status: string): string {
  const key = MEMBER_STATUS_KEYS[status]
  if (key && te(key)) return t(key)
  return t('admin.statusLabels.unknown')
}

function memberStatusBadge(status: string): string {
  return MEMBER_STATUS_CLASSES[status] ?? 'badge-neutral'
}

function unitStatusLabel(status: string): string {
  const key = UNIT_STATUS_KEYS[status]
  return key ? t(key) : t('admin.statusLabels.unknown')
}

function formatDateOnly(value: string | null | undefined): string {
  if (!value) return t('admin.common.emptyValue')
  return formatUtcDate(value)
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
    detail.value = await api.request<OrderDetailResponse>(`/admin/orders/${encodeURIComponent(itemId.value)}/detail`, {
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

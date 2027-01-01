<template>
  <section class="space-y-6">
    <NuxtLink :to="localePath('/portal/orders')" class="btn btn-text btn-sm -ml-2">
      <span class="icon-[tabler--arrow-left] size-4"></span>
      {{ $t('portal.orders.detail.back') }}
    </NuxtLink>

    <div
      v-if="pending"
      class="rounded-box border border-base-content/10 bg-base-100 p-10 text-center text-sm text-base-content/65"
      aria-busy="true"
    >
      <span class="loading loading-spinner loading-md text-primary"></span>
      <p class="mt-3">{{ $t('portal.orders.loading') }}</p>
    </div>

    <div
      v-else-if="forbidden"
      class="rounded-box border border-warning/30 bg-warning/5 p-8 text-center sm:p-12"
    >
      <span class="icon-[tabler--users] mx-auto size-14 text-warning"></span>
      <h1 class="mt-3 text-lg font-semibold">{{ $t('portal.membership.title') }}</h1>
      <p class="mx-auto mt-2 max-w-lg text-sm text-base-content/65">
        {{ $t('portal.membership.description') }}
      </p>
      <div class="mt-5 flex flex-wrap justify-center gap-2">
        <NuxtLink :to="localePath('/portal/support')" class="btn btn-primary btn-sm">
          <span class="icon-[tabler--headset] size-4"></span>
          {{ $t('portal.membership.contactSupport') }}
        </NuxtLink>
        <NuxtLink :to="localePath('/portal/orders')" class="btn btn-text btn-sm">
          {{ $t('portal.orders.detail.back') }}
        </NuxtLink>
      </div>
    </div>

    <div
      v-else-if="notFound"
      class="rounded-box border border-base-content/10 bg-base-100 p-10 text-center"
    >
      <h1 class="text-xl font-semibold">{{ $t('portal.orders.detail.notFoundTitle') }}</h1>
      <p class="mx-auto mt-2 max-w-md text-sm text-base-content/65">
        {{ $t('portal.orders.detail.notFoundDescription') }}
      </p>
      <NuxtLink :to="localePath('/portal/orders')" class="btn btn-primary btn-sm mt-5">
        {{ $t('portal.orders.detail.back') }}
      </NuxtLink>
    </div>

    <div
      v-else-if="error || !detail"
      class="rounded-box border border-error/30 bg-error/5 p-10 text-center"
    >
      <p class="text-sm text-error">{{ $t('portal.orders.detail.loadError') }}</p>
      <button type="button" class="btn btn-text btn-sm mt-4" @click="refresh()">
        {{ $t('portal.orders.retry') }}
      </button>
    </div>

    <template v-else>
      <AppAlert
        v-if="justPlaced"
        tone="success"
        variant="soft"
        :dismissible="false"
        :message="$t('portal.orders.detail.placedSuccess')"
      />

      <header class="rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5">
        <div class="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
          <div class="space-y-2">
            <h1 class="text-xl font-semibold text-base-content">
              {{ $t('portal.orders.orderLabel', { id: shortId(detail.order.id) }) }}
            </h1>
            <div class="flex flex-wrap items-center gap-2">
              <span class="badge" :class="orderStatusBadgeClass(detail.order.status)">
                {{ $t(orderStatusLabelKey(detail.order.status)) }}
              </span>
              <span class="badge badge-ghost badge-sm">
                {{ $t(paymentMethodLabelKey(detail.order.payment_method)) }}
              </span>
            </div>
            <p class="text-xs text-base-content/60">
              {{ $t('portal.orders.detail.placedAt', { date: formatDateTime(detail.order.created_at) }) }}
            </p>
            <p class="text-sm text-base-content/80">
              <span class="font-medium">{{ $t('portal.orders.detail.pickupCodeLabel') }}</span>
              <span class="ml-2 rounded bg-base-200 px-2 py-0.5 font-mono text-sm tracking-wider">{{ detail.order.pickup_code }}</span>
            </p>
          </div>

          <div class="text-left sm:text-right">
            <p class="text-xs uppercase tracking-wide text-base-content/55">
              {{ $t('portal.orders.detail.total') }}
            </p>
            <p class="text-2xl font-bold text-primary">
              {{ formatCents(detail.order.total_amount_cents, true) }}
            </p>
            <NuxtLink
              :to="localePath('/portal/catalog')"
              class="btn btn-primary btn-sm mt-3"
            >
              <span class="icon-[tabler--shopping-bag] size-4"></span>
              {{ $t('portal.orders.detail.continueShopping') }}
            </NuxtLink>
          </div>
        </div>
      </header>

      <section
        v-if="detail.order.payment_method === 'Pix' && pix"
        class="rounded-box border border-primary/20 bg-primary/5 p-5"
      >
        <div class="flex items-start gap-3">
          <span class="icon-[tabler--qrcode] mt-0.5 size-6 shrink-0 text-primary"></span>
          <div class="min-w-0 flex-1 space-y-3">
            <div>
              <h2 class="text-base font-semibold">{{ $t('portal.orders.detail.pixTitle') }}</h2>
              <p class="mt-1 text-sm text-base-content/70">
                {{ pixPending
                  ? $t('portal.orders.detail.pixPendingHint')
                  : pixConfirmed
                    ? $t('portal.orders.detail.pixConfirmedHint')
                    : $t('portal.orders.detail.pixFailedHint') }}
              </p>
            </div>

            <div v-if="pixPending && pix.br_code" class="space-y-2">
              <label class="label-text text-xs font-medium" for="pix-brcode">{{ $t('portal.orders.detail.pixCodeLabel') }}</label>
              <textarea
                id="pix-brcode"
                readonly
                class="textarea textarea-bordered w-full font-mono text-xs leading-relaxed"
                rows="4"
                :value="pix.br_code"
              ></textarea>
              <div class="flex flex-wrap items-center gap-2">
                <button type="button" class="btn btn-primary btn-sm" @click="copyPixCode">
                  <span :class="copied ? 'icon-[tabler--check]' : 'icon-[tabler--copy]'" class="size-4"></span>
                  {{ copied ? $t('portal.orders.detail.pixCopied') : $t('portal.orders.detail.pixCopy') }}
                </button>
                <p class="text-xs text-base-content/55">
                  {{ $t('portal.orders.detail.pixAmount', { amount: formatCents(pix.amount_cents, true) }) }}
                </p>
              </div>
            </div>

            <p v-else-if="pixConfirmed" class="text-sm font-medium text-success">
              {{ $t('portal.orders.detail.pixPaidAt', { date: pix.paid_at ? formatDateTime(pix.paid_at) : '' }) }}
            </p>

            <p v-else class="text-sm font-medium text-error">
              {{ $t('portal.orders.detail.pixFailedHint') }}
            </p>
          </div>
        </div>
      </section>

      <div class="rounded-box border border-base-content/10 bg-base-100 shadow-sm">
        <h2 class="border-b border-base-content/10 px-5 py-4 text-base font-semibold">
          {{ $t('portal.orders.detail.itemsTitle') }}
        </h2>

        <ul class="divide-y divide-base-content/10">
          <li
            v-for="item in detail.items"
            :key="item.id"
            class="flex items-center gap-4 px-5 py-4"
          >
            <div class="flex size-10 shrink-0 items-center justify-center rounded-box bg-base-200">
              <span class="icon-[tabler--package] size-5 text-base-content/40"></span>
            </div>

            <div class="min-w-0 flex-1">
              <p class="truncate text-sm font-semibold text-base-content">
                {{ item.product_name || $t('portal.orders.detail.productFallback') }}
              </p>
              <p class="mt-0.5 text-xs text-base-content/55">
                {{ $t('portal.orders.detail.unitPrice', { price: formatCents(item.unit_price_cents, true) }) }}
                <span aria-hidden="true">·</span>
                {{ $t('portal.orders.detail.quantity', { quantity: item.quantity }) }}
              </p>
            </div>

            <p class="shrink-0 text-sm font-bold text-base-content">
              {{ formatCents(item.line_total_cents, true) }}
            </p>
          </li>
        </ul>
      </div>

      <section
        v-if="detail.order.status === 'Open'"
        class="rounded-box border border-base-content/10 bg-base-100 p-5"
      >
        <div v-if="!confirmingCancel" class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
          <div>
            <h2 class="text-sm font-semibold">{{ $t('portal.orders.detail.cancelTitle') }}</h2>
            <p class="mt-1 text-xs text-base-content/60">
              {{ $t('portal.orders.detail.cancelDescription') }}
            </p>
          </div>
          <button
            type="button"
            class="btn btn-error btn-outline btn-sm shrink-0"
            @click="confirmingCancel = true"
          >
            <span class="icon-[tabler--circle-x] size-4"></span>
            {{ $t('portal.orders.detail.cancel') }}
          </button>
        </div>

        <div v-else class="space-y-3">
          <p class="text-sm font-semibold text-error">
            {{ $t('portal.orders.detail.cancelConfirm') }}
          </p>
          <p class="text-xs text-base-content/60">
            {{ $t('portal.orders.detail.cancelConfirmHint') }}
          </p>

          <div v-if="cancelError" class="alert alert-error alert-sm" role="alert">
            <span class="icon-[tabler--alert-circle] size-4 shrink-0"></span>
            <span class="text-xs">{{ cancelError }}</span>
          </div>

          <div class="flex flex-wrap gap-2">
            <button
              type="button"
              class="btn btn-error btn-sm"
              :disabled="cancelling"
              @click="cancelOrder"
            >
              <span v-if="cancelling" class="loading loading-spinner loading-xs" aria-hidden="true"></span>
              {{ $t('portal.orders.detail.confirmCancel') }}
            </button>
            <button
              type="button"
              class="btn btn-text btn-sm"
              :disabled="cancelling"
              @click="confirmingCancel = false"
            >
              {{ $t('portal.orders.detail.keepOrder') }}
            </button>
          </div>
        </div>
      </section>
    </template>
  </section>
</template>

<script setup lang="ts">
import { useApi, useApiFetch } from '~/composables/useApi'
import { useFormatters } from '~/composables/useFormatters'
import { useToast } from '~/composables/useToast'
import type { PortalOrderDetail } from '~/types/domain'
import { isMembershipRequiredError } from '~/utils/portal-error'
import {
  orderStatusBadgeClass,
  orderStatusLabelKey,
  paymentMethodLabelKey,
} from '~/utils/portal-order'

defineOptions({ name: 'PortalOrderDetailPage' })
definePageMeta({ layout: 'portal' })

const route = useRoute()
const localePath = useLocalePath()
const api = useApi()
const toast = useToast()
const { formatCents, formatDateTime } = useFormatters()
const { t } = useI18n()

const orderId = computed(() => String(route.params.id ?? ''))

const { data, pending, error, refresh } = useApiFetch<PortalOrderDetail>(
  () => `/portal/orders/${orderId.value}`,
)

const detail = computed(() => data.value)
const justPlaced = computed(() => route.query.placed === '1')
const copied = ref(false)

const pix = computed(() => detail.value?.pix ?? null)
const pixPending = computed(
  () => detail.value?.order.payment_method === 'Pix' && pix.value?.status === 'Pending',
)
const pixConfirmed = computed(
  () => detail.value?.order.payment_method === 'Pix' && pix.value?.status === 'Confirmed',
)

const notFound = computed(() => {
  const fetchError = error.value as { statusCode?: number; status?: number } | null
  return fetchError?.statusCode === 404 || fetchError?.status === 404
})

const forbidden = computed(() => isMembershipRequiredError(error.value))

const confirmingCancel = ref(false)
const cancelling = ref(false)
const cancelError = ref('')

function shortId(id: string): string {
  return id.slice(0, 8)
}

async function cancelOrder() {
  if (!detail.value || cancelling.value) return
  cancelling.value = true
  cancelError.value = ''
  try {
    await api.post(`/portal/orders/${orderId.value}/cancel`)
    toast.success(t('portal.orders.detail.cancelSuccess'))
    confirmingCancel.value = false
    await refresh()
  } catch (caught) {
    const normalized = caught as {
      data?: { error?: { message?: string } }
      message?: string
    }
    cancelError.value =
      normalized.data?.error?.message
      || normalized.message
      || t('portal.orders.detail.cancelError')
    toast.error(cancelError.value)
  } finally {
    cancelling.value = false
  }
}

async function copyPixCode() {
  const code = pix.value?.br_code
  if (!code) return
  try {
    await navigator.clipboard.writeText(code)
    copied.value = true
    window.setTimeout(() => {
      copied.value = false
    }, 2000)
  } catch {
    toast.error(t('portal.orders.detail.pixCopyError'))
  }
}
</script>

<template>
  <section class="space-y-6">
    <header class="flex flex-col gap-3 rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5 sm:flex-row sm:items-center sm:justify-between">
      <div>
        <h1 class="text-2xl font-semibold text-base-content">{{ $t('portal.orders.title') }}</h1>
        <p class="mt-2 text-sm text-base-content/65">{{ $t('portal.orders.subtitle') }}</p>
      </div>
      <NuxtLink :to="localePath('/portal/catalog')" class="btn btn-primary btn-sm shrink-0">
        <span class="icon-[tabler--plus] size-4"></span>
        {{ $t('portal.orders.newOrder') }}
      </NuxtLink>
    </header>

    <div
      v-if="forbidden"
      class="rounded-box border border-warning/30 bg-warning/5 p-8 text-center sm:p-12"
    >
      <span class="icon-[tabler--users] mx-auto size-14 text-warning"></span>
      <h2 class="mt-3 text-lg font-semibold">{{ $t('portal.membership.title') }}</h2>
      <p class="mx-auto mt-2 max-w-lg text-sm text-base-content/65">
        {{ $t('portal.membership.description') }}
      </p>
      <div class="mt-5 flex flex-wrap justify-center gap-2">
        <NuxtLink :to="localePath('/portal/support')" class="btn btn-primary btn-sm">
          <span class="icon-[tabler--headset] size-4"></span>
          {{ $t('portal.membership.contactSupport') }}
        </NuxtLink>
        <NuxtLink :to="localePath('/portal/catalog')" class="btn btn-ghost btn-sm">
          {{ $t('portal.orders.browseCatalog') }}
        </NuxtLink>
      </div>
    </div>

    <template v-else>
      <div v-if="error" class="alert alert-error">
        <span class="icon-[tabler--alert-circle] size-5 shrink-0"></span>
        <span>{{ $t('portal.orders.loadError') }}</span>
        <button type="button" class="btn btn-sm btn-ghost" @click="refresh()">
          {{ $t('portal.orders.retry') }}
        </button>
      </div>

      <div
        v-if="pending && orders.length === 0"
        class="rounded-box border border-base-content/10 bg-base-100 p-10 text-center text-sm text-base-content/65"
        aria-busy="true"
      >
        <span class="loading loading-spinner loading-md text-primary"></span>
        <p class="mt-3">{{ $t('portal.orders.loading') }}</p>
      </div>

      <div
        v-else-if="orders.length === 0 && !error"
        class="rounded-box border border-base-content/10 bg-base-100 p-10 text-center"
      >
        <span class="icon-[tabler--clipboard-list] mx-auto size-14 text-base-content/25"></span>
        <h2 class="mt-3 text-lg font-semibold">{{ $t('portal.orders.emptyTitle') }}</h2>
        <p class="mx-auto mt-2 max-w-md text-sm text-base-content/65">
          {{ $t('portal.orders.emptyDescription') }}
        </p>
        <NuxtLink :to="localePath('/portal/catalog')" class="btn btn-primary btn-sm mt-5">
          {{ $t('portal.orders.browseCatalog') }}
        </NuxtLink>
      </div>

      <ul v-else class="space-y-3">
      <li v-for="order in orders" :key="order.id">
        <NuxtLink
          :to="localePath(`/portal/orders/${order.id}`)"
          class="flex flex-col gap-3 rounded-box border border-base-content/10 bg-base-100 p-4 shadow-sm transition-shadow hover:shadow-md focus-visible:outline-2 focus-visible:outline-primary sm:flex-row sm:items-center sm:justify-between sm:p-5"
        >
          <div class="min-w-0 space-y-1.5">
            <div class="flex flex-wrap items-center gap-2">
              <p class="text-sm font-semibold text-base-content">
                {{ $t('portal.orders.orderLabel', { id: shortId(order.id) }) }}
              </p>
              <span class="badge badge-sm" :class="orderStatusBadgeClass(order.status)">
                {{ $t(orderStatusLabelKey(order.status)) }}
              </span>
            </div>
            <p class="text-xs text-base-content/60">
              {{ $t('portal.orders.placedOn', { date: formatDateMedium(order.created_at) }) }}
            </p>
            <p class="text-xs text-base-content/50">
              {{ $t(paymentMethodLabelKey(order.payment_method)) }}
            </p>
          </div>

          <div class="flex items-center justify-between gap-4 sm:justify-end">
            <p class="text-lg font-bold text-primary">
              {{ formatCents(order.total_amount_cents, true) }}
            </p>
            <span class="btn btn-ghost btn-sm btn-circle" aria-hidden="true">
              <span class="icon-[tabler--chevron-right] size-5"></span>
            </span>
          </div>
        </NuxtLink>
      </li>
    </ul>
    </template>
  </section>
</template>

<script setup lang="ts">
import { useApiFetch } from '~/composables/useApi'
import { useFormatters } from '~/composables/useFormatters'
import type { Order } from '~/types/domain'
import { isMembershipRequiredError } from '~/utils/portal-error'
import {
  orderStatusBadgeClass,
  orderStatusLabelKey,
  paymentMethodLabelKey,
} from '~/utils/portal-order'

defineOptions({ name: 'PortalOrdersIndexPage' })
definePageMeta({ layout: 'portal' })

const localePath = useLocalePath()
const { formatCents, formatDateMedium } = useFormatters()

const { data, pending, error, refresh } = useApiFetch<Order[]>('/portal/orders')

const orders = computed<Order[]>(() => data.value ?? [])
const forbidden = computed(() => isMembershipRequiredError(error.value))

function shortId(id: string): string {
  return id.slice(0, 8)
}
</script>

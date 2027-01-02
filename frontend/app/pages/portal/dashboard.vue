<template>
  <section class="space-y-6">
    <header class="rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5">
      <h1 class="text-2xl font-semibold text-base-content">{{ $t('portal.dashboard.title') }}</h1>
      <p class="mt-2 max-w-2xl text-sm text-base-content/65">
        {{ $t('portal.dashboard.description') }}
      </p>
      <div class="mt-4 flex flex-wrap gap-2">
        <NuxtLink :to="localePath('/portal/catalog')" class="btn btn-primary btn-sm">
          <span class="icon-[tabler--shopping-bag] size-4"></span>
          {{ $t('portal.dashboard.startShopping') }}
        </NuxtLink>
        <NuxtLink :to="localePath('/portal/orders')" class="btn btn-outline btn-sm">
          <span class="icon-[tabler--clipboard-list] size-4"></span>
          {{ $t('portal.dashboard.viewOrders') }}
        </NuxtLink>
      </div>
    </header>

    <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      <NuxtLink
        v-for="action in actions"
        :key="action.to"
        :to="localePath(action.to)"
        class="card card-compact group border border-base-content/10 bg-base-100 p-5 shadow-sm transition-shadow hover:shadow-md focus-visible:outline-2 focus-visible:outline-primary"
      >
        <div class="flex items-start gap-3">
          <span class="flex size-11 shrink-0 items-center justify-center rounded-box bg-primary/10 text-primary">
            <span :class="`icon-[tabler--${action.icon}] size-6`"></span>
          </span>
          <div class="min-w-0">
            <h2 class="text-sm font-semibold text-base-content">{{ action.title }}</h2>
            <p class="mt-1 text-xs leading-relaxed text-base-content/60">{{ action.description }}</p>
          </div>
        </div>
      </NuxtLink>
    </div>

    <div class="grid gap-6 xl:grid-cols-3">
      <div class="rounded-box border border-base-content/10 bg-base-100 p-5 shadow-sm">
        <h2 class="text-base font-semibold">{{ $t('portal.dashboard.chartOrdersPerMonth') }}</h2>
        <BarChart
          :data="ordersPerMonthData"
          :categories="ordersPerMonthCategories"
          :y-axis="['total']"
          x-axis="month"
          :height="260"
        />
      </div>

      <div class="rounded-box border border-base-content/10 bg-base-100 p-5 shadow-sm">
        <h2 class="text-base font-semibold">{{ $t('portal.dashboard.chartOrdersByStatus') }}</h2>
        <DonutChart
          :data="ordersByStatusDonut.data"
          :categories="ordersByStatusDonut.categories"
          name-key="label"
          value-key="value"
          :height="260"
        />
      </div>

      <div class="rounded-box border border-base-content/10 bg-base-100 p-5 shadow-sm">
        <h2 class="text-base font-semibold">{{ $t('portal.dashboard.chartBalanceHistory') }}</h2>
        <AreaChart
          :data="balanceHistoryChartData"
          :categories="balanceHistoryCategories"
          x-axis="date"
          :height="260"
        />
      </div>
    </div>

    <div class="rounded-box border border-base-content/10 bg-base-100 shadow-sm">
      <div class="flex items-center justify-between gap-3 border-b border-base-content/10 px-5 py-4">
        <h2 class="text-base font-semibold">{{ $t('portal.dashboard.recentOrders') }}</h2>
        <NuxtLink :to="localePath('/portal/orders')" class="btn btn-text btn-sm">
          {{ $t('portal.dashboard.viewAll') }}
          <span class="icon-[tabler--arrow-right] size-4"></span>
        </NuxtLink>
      </div>

      <div v-if="ordersPending" class="p-8 text-center" aria-busy="true">
        <span class="loading loading-spinner loading-md text-primary"></span>
      </div>

      <div v-else-if="ordersForbidden" class="p-6">
        <div class="flex flex-col items-start gap-3 rounded-box border border-warning/30 bg-warning/5 p-4 sm:flex-row sm:items-center sm:justify-between">
          <p class="text-sm text-base-content/75">{{ $t('portal.membership.description') }}</p>
          <div class="flex shrink-0 gap-2">
            <NuxtLink :to="localePath('/portal/membership')" class="btn btn-warning btn-sm">
              <span class="icon-[tabler--user-plus] size-4"></span>
              {{ $t('portal.membership.applyCta') }}
            </NuxtLink>
            <NuxtLink :to="localePath('/portal/support')" class="btn btn-soft btn-sm">
              <span class="icon-[tabler--headset] size-4"></span>
              {{ $t('portal.membership.contactSupport') }}
            </NuxtLink>
          </div>
        </div>
      </div>

      <div v-else-if="ordersError" class="p-6">
        <AppAlert tone="error" :dismissible="false">
          {{ $t('portal.orders.loadError') }}
          <template #action>
            <button type="button" class="btn btn-sm btn-text" @click="refreshOrders()">
              {{ $t('portal.orders.retry') }}
            </button>
          </template>
        </AppAlert>
      </div>

      <div v-else-if="recentOrders.length === 0" class="flex flex-col items-center gap-3 p-10 text-center">
        <span class="icon-[tabler--clipboard-list] size-12 text-base-content/25"></span>
        <p class="text-sm font-semibold">{{ $t('portal.dashboard.noOrdersTitle') }}</p>
        <p class="max-w-sm text-xs text-base-content/60">
          {{ $t('portal.dashboard.noOrdersDescription') }}
        </p>
        <NuxtLink :to="localePath('/portal/catalog')" class="btn btn-primary btn-sm mt-1">
          {{ $t('portal.dashboard.startShopping') }}
        </NuxtLink>
      </div>

      <ul v-else class="divide-y divide-base-content/10">
        <li v-for="order in recentOrders" :key="order.id">
          <NuxtLink
            :to="localePath(`/portal/orders/${order.id}`)"
            class="flex items-center justify-between gap-3 px-5 py-3.5 transition-colors hover:bg-base-200/50"
          >
            <div class="min-w-0">
              <p class="truncate text-sm font-semibold">
                {{ $t('portal.orders.orderLabel', { id: order.id.slice(0, 8) }) }}
              </p>
              <p class="mt-0.5 text-xs text-base-content/55">
                {{ formatDateMedium(order.created_at) }}
              </p>
            </div>
            <div class="flex shrink-0 items-center gap-3">
              <span class="badge badge-sm" :class="orderStatusBadgeClass(order.status)">
                {{ $t(orderStatusLabelKey(order.status)) }}
              </span>
              <span class="text-sm font-bold text-primary">
                {{ formatCents(order.total_amount_cents, true) }}
              </span>
            </div>
          </NuxtLink>
        </li>
      </ul>
    </div>
  </section>
</template>

<script setup lang="ts">
import { useApiFetch } from '~/composables/useApi'
import { useFormatters } from '~/composables/useFormatters'
import type { CreditBalancePoint, Order, PortalOrdersAnalytics } from '~/types/domain'
import { buildStatusDonut } from '~/utils/dashboard-charts'
import { isMembershipRequiredError } from '~/utils/portal-error'
import {
  orderStatusBadgeClass,
  orderStatusLabelKey,
} from '~/utils/portal-order'

defineOptions({ name: 'PortalDashboardPage' })
definePageMeta({ layout: 'portal' })

const localePath = useLocalePath()
const { t } = useI18n()
const { formatCents, formatDateMedium } = useFormatters()

const {
  data: ordersData,
  pending: ordersPending,
  error: ordersError,
  refresh: refreshOrders,
} = useApiFetch<Order[]>('/portal/orders')

const recentOrders = computed<Order[]>(() => (ordersData.value ?? []).slice(0, 5))
const ordersForbidden = computed(() => isMembershipRequiredError(ordersError.value))

const { data: ordersAnalyticsData } = useApiFetch<PortalOrdersAnalytics | null>(
  '/portal/orders/analytics',
  { default: () => null },
)
const { data: balanceHistoryData } = useApiFetch<CreditBalancePoint[]>(
  '/portal/credit/balance-history',
  { default: () => [] },
)

const ordersPerMonthData = computed(() =>
  (ordersAnalyticsData.value?.orders_per_month ?? []).map((point) => ({
    month: formatDateMedium(point.month),
    total: point.total_cents / 100,
  })),
)
const ordersPerMonthCategories = computed(() => ({
  total: { name: t('portal.dashboard.monthlyTotal') },
}))
const ordersByStatusDonut = computed(() =>
  buildStatusDonut(ordersAnalyticsData.value?.orders_by_status ?? [], orderStatusLabelKey, t),
)
const balanceHistoryChartData = computed(() =>
  (balanceHistoryData.value ?? []).map((point) => ({
    date: formatDateMedium(point.date),
    balance: point.balance_cents / 100,
  })),
)
const balanceHistoryCategories = computed(() => ({
  balance: { name: t('portal.dashboard.balanceAmount') },
}))

const actions = computed(() => [
  {
    to: '/portal/catalog',
    icon: 'shopping-bag',
    title: t('portal.dashboard.actions.catalogTitle'),
    description: t('portal.dashboard.actions.catalogDescription'),
  },
  {
    to: '/portal/orders',
    icon: 'clipboard-list',
    title: t('portal.dashboard.actions.ordersTitle'),
    description: t('portal.dashboard.actions.ordersDescription'),
  },
  {
    to: '/portal/support',
    icon: 'message-circle-exclamation',
    title: t('portal.dashboard.actions.supportTitle'),
    description: t('portal.dashboard.actions.supportDescription'),
  },
])
</script>

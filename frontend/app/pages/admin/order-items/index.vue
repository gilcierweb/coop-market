<template>
  <AdminPageShell
    icon="list"
    title-key="admin.orderItems.title"
    description-key="admin.orderItems.description"
    :breadcrumb-items="breadcrumbItems"
  >
    <template #header-actions>
      <NuxtLink :to="localePath('/admin/order-items/new')" class="btn btn-primary">
        <span class="icon-[tabler--plus] size-4.5"></span>
        {{ $t('admin.common.new') }}
      </NuxtLink>
      <button type="button" class="btn btn-soft" :disabled="pending" @click="refresh()">
        <span class="icon-[tabler--refresh] size-4.5"></span>
        {{ $t('admin.common.refresh') }}
      </button>
    </template>

    <AppDataTable
      :data="items"
      :columns="columns"
      :row-id-key="'id'"
      :search-placeholder="$t('admin.common.searchPlaceholder')"
      :search-label="$t('admin.common.search')"
      :total-label="$t('admin.common.total')"
      :total="paginationMeta.total"
      :page="pagination.page"
      :page-size="pagination.perPage"
      :page-count="paginationMeta.totalPages"
      :page-sizes="pageSizes"
      :loading="pending"
      :error="requestError"
      :empty-label="$t('admin.common.empty')"
      :loading-label="$t('admin.common.loadingRecords')"
      :show-refresh="false"
      :height="540"
      :enable-sorting="false"
      :enable-global-filter="false"
      mode="server"
      :sorting="sorting"
      @update:search="setSearch"
      @update:page="setPage"
      @update:page-size="setPageSize"
      @update:sorting="setSorting"
    />
  </AdminPageShell>
</template>

<script setup lang="ts">
defineOptions({ name: 'AdminOrderItemsIndexPage' })

import { h, resolveComponent } from 'vue'
import type { DataTableColumn } from '~/types/data-table'
import { formatCentsBRL } from '~/utils/format-money'

definePageMeta({ layout: 'admin', keepalive: true })

const { t } = useI18n()
const localePath = useLocalePath()
const lookup = useAdminLookup()
onMounted(async () => {
  await Promise.all([lookup.load('orders'), lookup.load('products')])
})

const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin/dashboard') },
  { label: t('admin.orderItems.title') },
])

interface OrderItemRow {
  id: string
  order_id?: string
  product_id?: string
  quantity?: number
  unit_price_cents?: number
  [key: string]: unknown
}

const {
  pagination,
  paginationMeta,
  pageSizes,
  items,
  pending,
  requestError,
  refresh,
  setPage,
  setPageSize,
  sorting,
  setSorting,
  setSearch,
} = useTablePagination<OrderItemRow>(() => ({
  key: 'order-items-index',
  url: '/admin/order-items',
}))

const columns = computed<DataTableColumn<OrderItemRow>[]>(() => [
  {
    id: 'product_id',
    accessorKey: 'product_id',
    header: () => t('admin.common.columns.product'),
    enableSorting: false,
    cell: (info) => lookup.resolveLabel('products', String(info.getValue() ?? '')),
    meta: { align: 'left' },
  },
  {
    id: 'order_id',
    accessorKey: 'order_id',
    header: () => t('admin.common.columns.order'),
    enableSorting: false,
    cell: (info) => {
      const value = String(info.getValue() ?? '')
      return value ? `#${value.slice(0, 8)}` : t('admin.common.emptyValue')
    },
    meta: { align: 'left' },
  },
  {
    id: 'quantity',
    accessorKey: 'quantity',
    header: () => t('admin.common.columns.quantity'),
    enableSorting: false,
    cell: (info) => info.getValue() ?? t('admin.common.emptyValue'),
    meta: { align: 'right' },
  },
  {
    id: 'unit_price_cents',
    accessorKey: 'unit_price_cents',
    header: () => t('admin.common.columns.unitPrice'),
    enableSorting: false,
    cell: (info) => formatCentsBRL(info.getValue()),
    meta: { align: 'right' },
  },
  {
    id: 'line_total',
    header: () => t('admin.common.columns.total'),
    enableSorting: false,
    cell: (info) => {
      const row = info.row.original
      return formatCentsBRL(Number(row.quantity ?? 0) * Number(row.unit_price_cents ?? 0))
    },
    meta: { align: 'right' },
  },
  {
    id: 'created_at',
    accessorKey: 'created_at',
    header: () => t('admin.common.columns.createdAt'),
    enableSorting: false,
    cell: (info) => {
      const value = info.getValue()
      if (!value) return t('admin.common.emptyValue')
      const date = new Date(String(value))
      if (Number.isNaN(date.getTime())) return String(value)
      return new Intl.DateTimeFormat('pt-BR', { dateStyle: 'short', timeStyle: 'short' }).format(date)
    },
    meta: { align: 'left' },
  },
  {
    id: 'actions',
    header: () => t('admin.common.columns.actions'),
    enableSorting: false,
    cell: (info) => {
      const row = info.row.original as Row
      const parentId = row?.order_id ? String(row.order_id) : ''
      const NuxtLink = resolveComponent('NuxtLink')
      if (!parentId) return null
      return h('div', { class: 'flex justify-end gap-1.5' }, [
        h(NuxtLink, { to: localePath(`/admin/orders/${parentId}`), class: 'btn btn-circle btn-text btn-sm', 'aria-label': t('admin.common.columns.order') }, () => h('span', { class: 'icon-[tabler--eye] size-4.5' })),
      ])
    },
    meta: { align: 'right' },
  },
])

</script>

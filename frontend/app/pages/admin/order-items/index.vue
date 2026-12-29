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
      :search-placeholder="'Buscar itens...'"
      :search-label="$t('admin.common.search')"
      :total-label="$t('admin.common.total')"
      :total="paginationMeta.total"
      :page="pagination.page"
      :page-size="pagination.perPage"
      :page-count="paginationMeta.totalPages"
      :page-sizes="pageSizes"
      :loading="pending"
      :error="requestError"
      :empty-label="'Nenhum item encontrado.'"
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

import type { DataTableColumn } from '~/types/data-table'

definePageMeta({ layout: 'admin', keepalive: true })

const { t } = useI18n()
const localePath = useLocalePath()

const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin/dashboard') },
  { label: t('admin.orderItems.title') },
])

interface OrderItemRow { id: string; [key: string]: unknown }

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
    id: 'order_id',
    accessorKey: 'order_id',
    header: () => 'Pedido',
    enableSorting: false,
    cell: (info) => info.getValue() ?? t('admin.common.emptyValue'),
    meta: { align: 'left' },
  },
  {
    id: 'product_id',
    accessorKey: 'product_id',
    header: () => 'Produto',
    enableSorting: false,
    cell: (info) => info.getValue() ?? t('admin.common.emptyValue'),
    meta: { align: 'left' },
  },
  {
    id: 'quantity',
    accessorKey: 'quantity',
    header: () => 'Qtd',
    enableSorting: false,
    cell: (info) => info.getValue() ?? t('admin.common.emptyValue'),
    meta: { align: 'left' },
  },
  {
    id: 'unit_price_cents',
    accessorKey: 'unit_price_cents',
    header: () => 'Preço unitário (centavos)',
    enableSorting: false,
    cell: (info) => info.getValue() ?? t('admin.common.emptyValue'),
    meta: { align: 'left' },
  },
])

</script>

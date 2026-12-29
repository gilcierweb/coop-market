<template>
  <AdminPageShell
    icon="list"
    title-key="admin.financialEntries.title"
    description-key="admin.financialEntries.description"
    :breadcrumb-items="breadcrumbItems"
  >
    <template #header-actions>
      <NuxtLink :to="localePath('/admin/financial-entries/new')" class="btn btn-primary">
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
      :search-placeholder="'Buscar lançamentos...'"
      :search-label="$t('admin.common.search')"
      :total-label="$t('admin.common.total')"
      :total="paginationMeta.total"
      :page="pagination.page"
      :page-size="pagination.perPage"
      :page-count="paginationMeta.totalPages"
      :page-sizes="pageSizes"
      :loading="pending"
      :error="requestError"
      :empty-label="'Nenhum lançamento encontrado.'"
      :loading-label="$t('admin.common.loadingRecords')"
      :show-refresh="false"
      :height="540"
      :enable-sorting="false"
      :enable-global-filter="false"
      mode="server"
      :sorting="sorting"
      @update:search="setSearch"
      @row-click="onRowClick"
      @update:page="setPage"
      @update:page-size="setPageSize"
      @update:sorting="setSorting"
    />
  </AdminPageShell>
</template>

<script setup lang="ts">
defineOptions({ name: 'AdminFinancialEntriesIndexPage' })

import type { DataTableColumn } from '~/types/data-table'

definePageMeta({ layout: 'admin', keepalive: true })

const { t } = useI18n()
const localePath = useLocalePath()

const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin/dashboard') },
  { label: t('admin.financialEntries.title') },
])

interface FinancialEntryRow { id: string; [key: string]: unknown }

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
} = useTablePagination<FinancialEntryRow>(() => ({
  key: 'financial-entries-index',
  url: '/admin/financial-entries',
}))

const columns = computed<DataTableColumn<FinancialEntryRow>[]>(() => [
  {
    id: 'member_id',
    accessorKey: 'member_id',
    header: () => 'Membro',
    enableSorting: false,
    cell: (info) => info.getValue() ?? t('admin.common.emptyValue'),
    meta: { align: 'left' },
  },
  {
    id: 'entry_type',
    accessorKey: 'entry_type',
    header: () => 'Tipo',
    enableSorting: false,
    cell: (info) => info.getValue() ?? t('admin.common.emptyValue'),
    meta: { align: 'left' },
  },
  {
    id: 'amount_cents',
    accessorKey: 'amount_cents',
    header: () => 'Valor (centavos)',
    enableSorting: false,
    cell: (info) => info.getValue() ?? t('admin.common.emptyValue'),
    meta: { align: 'left' },
  },
  {
    id: 'created_at',
    accessorKey: 'created_at',
    header: () => 'Criado em',
    enableSorting: false,
    cell: (info) => info.getValue() ?? t('admin.common.emptyValue'),
    meta: { align: 'left' },
  },
])

function onRowClick(item: FinancialEntryRow) {
  navigateTo(localePath(`/admin/financial-entries/${item.id}`))
}

</script>

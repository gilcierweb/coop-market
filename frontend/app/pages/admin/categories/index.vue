<template>
  <AdminPageShell
    icon="list"
    title-key="admin.categories.title"
    description-key="admin.categories.description"
    :breadcrumb-items="breadcrumbItems"
  >
    <template #header-actions>
      <NuxtLink :to="localePath('/admin/categories/new')" class="btn btn-primary">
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
      :search-placeholder="'Buscar categorias...'"
      :search-label="$t('admin.common.search')"
      :total-label="$t('admin.common.total')"
      :total="paginationMeta.total"
      :page="pagination.page"
      :page-size="pagination.perPage"
      :page-count="paginationMeta.totalPages"
      :page-sizes="pageSizes"
      :loading="pending"
      :error="requestError"
      :empty-label="'Nenhuma categoria encontrada.'"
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
defineOptions({ name: 'AdminCategoriesIndexPage' })

import type { DataTableColumn } from '~/types/data-table'

definePageMeta({ layout: 'admin', keepalive: true })

const { t } = useI18n()
const localePath = useLocalePath()

const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin/dashboard') },
  { label: t('admin.categories.title') },
])

interface CategoryRow { id: string; [key: string]: unknown }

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
} = useTablePagination<CategoryRow>(() => ({
  key: 'categories-index',
  url: '/admin/categories',
}))

const columns = computed<DataTableColumn<CategoryRow>[]>(() => [
  {
    id: 'name',
    accessorKey: 'name',
    header: () => 'Nome',
    enableSorting: false,
    cell: (info) => info.getValue() ?? t('admin.common.emptyValue'),
    meta: { align: 'left' },
  },
  {
    id: 'slug',
    accessorKey: 'slug',
    header: () => 'Slug',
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

function onRowClick(item: CategoryRow) {
  navigateTo(localePath(`/admin/categories/${item.id}`))
}

</script>

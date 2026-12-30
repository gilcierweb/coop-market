<template>
  <AdminPageShell
    icon="arrows-exchange"
    title-key="admin.stockMovements.title"
    description-key="admin.stockMovements.description"
    :breadcrumb-items="breadcrumbItems"
  >
    <template #header-actions>
      <NuxtLink :to="localePath('/admin/stock-movements/new')" class="btn btn-primary">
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
defineOptions({ name: 'AdminStockMovementsIndexPage' })

import { h, resolveComponent } from 'vue'
import type { DataTableColumn } from '~/types/data-table'
import { formatCentsBRL } from '~/utils/format-money'

definePageMeta({ layout: 'admin', keepalive: true })

const { t } = useI18n()
const localePath = useLocalePath()
const lookup = useAdminLookup()
onMounted(async () => {
  await Promise.all([lookup.load('products')])
})


const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin/dashboard') },
  { label: t('admin.stockMovements.title') },
])

interface Row { id: string; [key: string]: unknown }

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
} = useTablePagination<Row>(() => ({
  key: 'stock-movements-index',
  url: '/admin/stock-movements',
}))

function enumLabel(value: unknown): string {
  if (value === null || value === undefined || value === '') return t('admin.common.emptyValue')
  const raw = String(value)
  const map: Record<string, string> = {
    active: 'Ativo', inactive: 'Inativo', pending: 'Pendente', approved: 'Aprovado', rejected: 'Rejeitado',
    suspended: 'Suspenso', blocked: 'Bloqueado', paid: 'Pago', open: 'Aberto', cancelled: 'Cancelado',
    fulfilled: 'Atendido', expired: 'Expirado', draft: 'Rascunho', submitted: 'Enviado', received: 'Recebido',
    accepted: 'Aceito', confirmed: 'Confirmado', picked_up: 'Retirado',
    upfront: 'À vista', mutual_credit: 'Crédito mútuo',
    order: 'Pedido', capital_share: 'Cota capital', surplus: 'Sobra',
    pix: 'Pix', bank_transfer: 'Transferência', cash: 'Dinheiro', card: 'Cartão',
    purchase_debit: 'Débito compra', payment_credit: 'Crédito pagamento', capital_share_credit: 'Crédito cota', surplus_credit: 'Crédito sobra', adjustment: 'Ajuste', reversal: 'Estorno',
    purchase_receipt: 'Entrada compra', order_reserved: 'Reserva pedido', order_released: 'Liberação pedido', adjustment_in: 'Ajuste entrada', adjustment_out: 'Ajuste saída',
    calculated: 'Calculado', distributed: 'Distribuído',
    equal_share: 'Cota igual', transaction_volume: 'Volume transações',
    email: 'E-mail', sms: 'SMS', whatsapp: 'WhatsApp', push: 'Push',
    credit_limit_warning: 'Alerta limite crédito', low_stock: 'Estoque baixo', order_status: 'Status pedido', surplus_distributed: 'Sobra distribuída', membership_status: 'Status membro',
    sent: 'Enviado', failed: 'Falhou', read: 'Lido',
    android: 'Android', ios: 'iOS',
    google: 'Google', apple: 'Apple',
    national_id: 'Documento de identidade', proof_of_address: 'Comprovante de endereço', selfie: 'Selfie',
  }
  return map[raw] ?? raw.replaceAll('_', ' ')
}

function dateLabel(value: unknown): string {
  if (!value) return t('admin.common.emptyValue')
  const raw = String(value)
  const date = new Date(raw)
  if (Number.isNaN(date.getTime())) return raw
  return new Intl.DateTimeFormat('pt-BR', { dateStyle: 'short', timeStyle: 'short' }).format(date)
}

const columns = computed<DataTableColumn<Row>[]>(() => [
  {
    id: 'product',
    header: () => t('admin.common.columns.product'),
    enableSorting: false,
    cell: (info) => lookup.resolveLabel('products', String(info.row.original.product_id ?? '')),
    meta: { align: 'left' },
  },
  {
    id: 'movement_type',
    accessorKey: 'movement_type',
    header: () => t('admin.common.columns.type'),
    enableSorting: false,
    cell: (info) => enumLabel(info.getValue()),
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
    id: 'reference_note',
    accessorKey: 'reference_note',
    header: () => t('admin.common.columns.reference'),
    enableSorting: false,
    cell: (info) => info.getValue() ?? t('admin.common.emptyValue'),
    meta: { align: 'left' },
  },
  {
    id: 'created_at',
    accessorKey: 'created_at',
    header: () => t('admin.common.columns.createdAt'),
    enableSorting: false,
    cell: (info) => dateLabel(info.getValue()),
    meta: { align: 'left' },
  },
  {
    id: 'actions',
    header: () => t('admin.common.columns.actions'),
    enableSorting: false,
    cell: (info) => {
      const row = info.row.original as Row
      const parentId = row?.product_id ? String(row.product_id) : ''
      const NuxtLink = resolveComponent('NuxtLink')
      if (!parentId) return null
      return h('div', { class: 'flex justify-end gap-1.5' }, [
        h(NuxtLink, { to: localePath(`/admin/products/${parentId}`), class: 'btn btn-circle btn-text btn-sm', 'aria-label': t('admin.common.columns.product') }, () => h('span', { class: 'icon-[tabler--eye] size-4.5' })),
      ])
    },
    meta: { align: 'right' },
  },
])

</script>

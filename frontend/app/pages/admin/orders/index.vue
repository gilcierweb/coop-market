<template>
  <AdminPageShell
    icon="shopping-cart"
    title-key="admin.orders.title"
    description-key="admin.orders.description"
    :breadcrumb-items="breadcrumbItems"
  >
    <template #header-actions>
      <NuxtLink :to="localePath('/admin/orders/new')" class="btn btn-primary">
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
      @row-click="onRowClick"
      @update:search="setSearch"
      @update:page="setPage"
      @update:page-size="setPageSize"
      @update:sorting="setSorting"
    />
  </AdminPageShell>
</template>

<script setup lang="ts">
defineOptions({ name: 'AdminOrdersIndexPage' })

import { h, resolveComponent } from 'vue'
import type { DataTableColumn } from '~/types/data-table'
import { formatCentsBRL } from '~/utils/format-money'

definePageMeta({ layout: 'admin', keepalive: true })

const { t } = useI18n()
const localePath = useLocalePath()
const lookup = useAdminLookup()
onMounted(async () => {
  await Promise.all([lookup.load('members'), lookup.load('units')])
})


const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin/dashboard') },
  { label: t('admin.orders.title') },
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
  key: 'orders-index',
  url: '/admin/orders',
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
    id: 'member',
    header: () => t('admin.common.columns.member'),
    enableSorting: false,
    cell: (info) => lookup.resolveLabel('members', String(info.row.original.member_id ?? '')),
    meta: { align: 'left' },
  },
  {
    id: 'unit',
    header: () => t('admin.common.columns.unit'),
    enableSorting: false,
    cell: (info) => lookup.resolveLabel('units', String(info.row.original.unit_id ?? '')),
    meta: { align: 'left' },
  },
  {
    id: 'status',
    accessorKey: 'status',
    header: () => t('admin.common.columns.status'),
    enableSorting: false,
    cell: (info) => enumLabel(info.getValue()),
    meta: { align: 'left' },
  },
  {
    id: 'payment_method',
    accessorKey: 'payment_method',
    header: () => t('admin.common.columns.paymentMethod'),
    enableSorting: false,
    cell: (info) => enumLabel(info.getValue()),
    meta: { align: 'left' },
  },
  {
    id: 'total_amount_cents',
    accessorKey: 'total_amount_cents',
    header: () => t('admin.common.columns.total'),
    enableSorting: false,
    cell: (info) => formatCentsBRL(info.getValue()),
    meta: { align: 'right' },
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
      const rowId = row?.id
      const NuxtLink = resolveComponent('NuxtLink')
      if (!rowId) return null
      return h('div', { class: 'flex justify-end gap-1.5' }, [
        h(NuxtLink, { to: localePath(`/admin/orders/${rowId}`), class: 'btn btn-circle btn-text btn-sm', 'aria-label': t('admin.common.details') }, () => h('span', { class: 'icon-[tabler--eye] size-4.5' })),
      ])
    },
    meta: { align: 'right' },
  },
])


function onRowClick(row: Row) {
  if (!row?.id) return
  navigateTo(localePath(`/admin/orders/${row.id}`))
}

</script>

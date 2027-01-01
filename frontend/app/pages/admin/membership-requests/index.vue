<template>
  <AdminPageShell
    icon="user-plus"
    title-key="admin.membershipRequests.title"
    description-key="admin.membershipRequests.description"
    :breadcrumb-items="breadcrumbItems"
  >
    <template #header-actions>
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

    <ConfirmDialog
      :open="decision?.mode === 'approve'"
      :title="$t('admin.membershipRequests.approveTitle')"
      :message="$t('admin.membershipRequests.approveMessage', { name: decision?.name ?? '' })"
      :confirm-label="$t('admin.membershipRequests.approve')"
      :pending="deciding"
      @confirm="onApproveConfirmed"
      @cancel="cancelDecision"
    />

    <div
      v-if="decision?.mode === 'reject'"
      class="fixed inset-0 z-50 flex items-center justify-center bg-base-content/40 p-4"
      role="presentation"
      @click.self="cancelDecision"
    >
      <div
        class="w-full max-w-md rounded-box border border-base-content/10 bg-base-100 p-6 shadow-lg"
        role="alertdialog"
        aria-modal="true"
        :aria-label="$t('admin.membershipRequests.rejectTitle')"
      >
        <h2 class="text-lg font-semibold text-base-content">
          {{ $t('admin.membershipRequests.rejectTitle') }}
        </h2>
        <label class="mt-3 block text-sm font-semibold" for="membershipRejectReason">
          {{ $t('admin.membershipRequests.reasonLabel') }}
        </label>
        <textarea
          id="membershipRejectReason"
          v-model="rejectReason"
          class="textarea mt-2 w-full"
          rows="3"
          :placeholder="$t('admin.membershipRequests.reasonPlaceholder')"
        ></textarea>
        <div class="mt-6 flex items-center justify-end gap-3">
          <button
            type="button"
            class="btn btn-ghost"
            :disabled="deciding"
            @click="cancelDecision"
          >
            {{ $t('common.cancel') }}
          </button>
          <button
            type="button"
            class="btn btn-error"
            :disabled="deciding"
            @click="onRejectConfirmed"
          >
            <span v-if="deciding" class="icon-[tabler--loader-2] size-4 animate-spin"></span>
            {{ $t('admin.membershipRequests.reject') }}
          </button>
        </div>
      </div>
    </div>
  </AdminPageShell>
</template>

<script setup lang="ts">
import { computed, h, onMounted, ref } from 'vue'
import type { DataTableColumn } from '~/types/data-table'
import ConfirmDialog from '~/components/admin/ConfirmDialog.vue'
import { useApi } from '~/composables/useApi'
import { formatDateTime } from '~/utils/format-date'

// Unique component name: NuxtPage collects keepalive page names globally.
defineOptions({ name: 'AdminMembershipRequestsIndexPage' })

definePageMeta({ layout: 'admin', keepalive: true })

const { t } = useI18n()
const localePath = useLocalePath()
const lookup = useAdminLookup()
const api = useApi()
const toast = useToast()

onMounted(async () => {
  await lookup.load('units')
})

const breadcrumbItems = computed(() => [
  { label: t('admin.common.dashboard'), to: localePath('/admin/dashboard') },
  { label: t('admin.membershipRequests.title') },
])

interface Row {
  id: string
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
} = useTablePagination<Row>(() => ({
  key: 'membership-requests-index',
  url: '/admin/membership-requests',
}))

type DecisionMode = 'approve' | 'reject'
const decision = ref<{ id: string; name: string; mode: DecisionMode } | null>(null)
const deciding = ref(false)
const rejectReason = ref('')

function statusLabel(value: unknown): string {
  const raw = String(value ?? '')
  if (!raw) return t('admin.common.emptyValue')
  return t(`admin.membershipRequests.status.${raw.toLowerCase()}`)
}

function dateLabel(value: unknown): string {
  return value ? formatDateTime(String(value)) : t('admin.common.emptyValue')
}

function errorText(error: unknown): string {
  const normalized = error as {
    data?: { error?: { message?: string } }
    message?: string
  }
  return (
    normalized.data?.error?.message
    || normalized.message
    || t('admin.membershipRequests.actionError')
  )
}

const columns = computed<DataTableColumn<Row>[]>(() => [
  {
    id: 'full_name',
    accessorKey: 'full_name',
    header: () => t('admin.membershipRequests.columns.fullName'),
    enableSorting: false,
    cell: (info) => info.getValue() ?? t('admin.common.emptyValue'),
    meta: { align: 'left' },
  },
  {
    id: 'unit',
    header: () => t('admin.membershipRequests.columns.unit'),
    enableSorting: false,
    cell: (info) => lookup.resolveLabel('units', String(info.row.original.unit_id ?? '')),
    meta: { align: 'left' },
  },
  {
    id: 'status',
    accessorKey: 'status',
    header: () => t('admin.common.columns.status'),
    enableSorting: false,
    cell: (info) => statusLabel(info.getValue()),
    meta: { align: 'left' },
  },
  {
    id: 'created_at',
    accessorKey: 'created_at',
    header: () => t('admin.membershipRequests.columns.createdAt'),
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
      // Only a pending application can be decided; decided rows show no action.
      if (String(row.status ?? '') !== 'Pending') return null
      const rowId = row.id
      if (!rowId) return null
      const name = String(row.full_name ?? '')
      return h('div', { class: 'flex justify-end gap-1.5' }, [
        h(
          'button',
          {
            type: 'button',
            class: 'btn btn-circle btn-text btn-sm text-success',
            'aria-label': t('admin.membershipRequests.approve'),
            onClick: () => openDecision(String(rowId), name, 'approve'),
          },
          () => h('span', { class: 'icon-[tabler--check] size-4.5' }),
        ),
        h(
          'button',
          {
            type: 'button',
            class: 'btn btn-circle btn-text btn-sm text-error',
            'aria-label': t('admin.membershipRequests.reject'),
            onClick: () => openDecision(String(rowId), name, 'reject'),
          },
          () => h('span', { class: 'icon-[tabler--x] size-4.5' }),
        ),
      ])
    },
    meta: { align: 'right' },
  },
])

function openDecision(id: string, name: string, mode: DecisionMode) {
  decision.value = { id, name, mode }
  rejectReason.value = ''
}

function cancelDecision() {
  if (deciding.value) return
  decision.value = null
}

async function onApproveConfirmed() {
  if (!decision.value || deciding.value) return
  deciding.value = true
  try {
    await api.post(`/admin/membership-requests/${decision.value.id}/approve`)
    toast.success(t('admin.membershipRequests.approvedToast'))
    decision.value = null
    await refresh()
  } catch (error) {
    toast.error(errorText(error))
  } finally {
    deciding.value = false
  }
}

async function onRejectConfirmed() {
  if (!decision.value || deciding.value) return
  deciding.value = true
  try {
    await api.post(`/admin/membership-requests/${decision.value.id}/reject`, {
      body: { reason: rejectReason.value.trim() || null },
    })
    toast.success(t('admin.membershipRequests.rejectedToast'))
    decision.value = null
    await refresh()
  } catch (error) {
    toast.error(errorText(error))
  } finally {
    deciding.value = false
  }
}
</script>
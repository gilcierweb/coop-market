<template>
  <section class="space-y-6">
    <header>
      <h1 class="text-2xl font-semibold text-base-content">{{ $t('portal.statement.title') }}</h1>
      <p class="mt-2 text-sm text-base-content/65">{{ $t('portal.statement.subtitle') }}</p>
    </header>

    <AppAlert v-if="error" tone="error" :dismissible="false">
      {{ $t('portal.statement.loadError') }}
      <template #action>
        <button
          type="button"
          class="btn btn-outline btn-error btn-sm"
          @click="refresh()"
        >
          {{ $t('portal.statement.retry') }}
        </button>
      </template>
    </AppAlert>

    <div
      v-if="pending && !statement"
      class="rounded-box border border-base-content/10 bg-base-100 p-10 text-center text-sm text-base-content/65"
      aria-busy="true"
    >
      <span class="loading loading-spinner loading-md text-primary"></span>
      <p class="mt-3">{{ $t('portal.statement.loading') }}</p>
    </div>

    <template v-else-if="statement">
      <div class="grid gap-4 sm:grid-cols-2">
        <div class="rounded-box border border-base-content/10 bg-base-100 p-5 shadow-sm">
          <p class="text-xs uppercase tracking-wide text-base-content/55">
            {{ $t('portal.statement.creditLimit') }}
          </p>
          <p class="mt-1 text-2xl font-bold text-base-content">
            {{ formatCents(statement.credit_limit_cents, true) }}
          </p>
        </div>
        <div class="rounded-box border border-base-content/10 bg-base-100 p-5 shadow-sm">
          <p class="text-xs uppercase tracking-wide text-base-content/55">
            {{ $t('portal.statement.currentBalance') }}
          </p>
          <p
            class="mt-1 text-2xl font-bold"
            :class="statement.balance_cents < 0 ? 'text-error' : 'text-success'"
          >
            {{ formatCents(statement.balance_cents, true) }}
          </p>
          <p class="mt-1 text-xs text-base-content/55">
            {{ $t('portal.statement.balanceNote') }}
          </p>
        </div>
      </div>

      <div class="rounded-box border border-base-content/10 bg-base-100 shadow-sm">
        <h2 class="border-b border-base-content/10 px-5 py-4 text-base font-semibold">
          {{ $t('portal.statement.entriesTitle') }}
        </h2>

        <div
          v-if="statement.entries.length === 0"
          class="p-10 text-center"
        >
          <span class="icon-[tabler--receipt] mx-auto size-14 text-base-content/25"></span>
          <h3 class="mt-3 text-lg font-semibold">{{ $t('portal.statement.emptyTitle') }}</h3>
          <p class="mx-auto mt-2 max-w-md text-sm text-base-content/65">
            {{ $t('portal.statement.emptyDescription') }}
          </p>
        </div>

        <ul v-else class="divide-y divide-base-content/10">
          <li
            v-for="entry in statement.entries"
            :key="entry.id"
            class="flex items-center gap-4 px-5 py-4"
          >
            <div class="min-w-0 flex-1">
              <p class="text-sm font-semibold text-base-content">
                {{ $t(entryTypeLabelKey(entry.entry_type)) }}
              </p>
              <p class="mt-0.5 text-xs text-base-content/55">
                {{ formatDateTime(entry.created_at) }}
              </p>
              <p v-if="entry.reference_note" class="mt-0.5 text-xs text-base-content/50">
                {{ entry.reference_note }}
              </p>
            </div>
            <p
              class="shrink-0 text-sm font-bold"
              :class="entryDeltaCents(entry, statement.entries) < 0 ? 'text-error' : 'text-success'"
            >
              {{ formatSignedCents(entryDeltaCents(entry, statement.entries)) }}
            </p>
          </li>
        </ul>
      </div>
    </template>
  </section>
</template>

<script setup lang="ts">
import { useApiFetch } from '~/composables/useApi'
import { useFormatters } from '~/composables/useFormatters'
import type { PortalStatement } from '~/types/domain'
import { entryDeltaCents, entryTypeLabelKey } from '~/utils/portal-statement'

defineOptions({ name: 'PortalStatementIndexPage' })
definePageMeta({ layout: 'portal' })

const { formatCents, formatDateTime } = useFormatters()

const { data, pending, error, refresh } = useApiFetch<PortalStatement>('/portal/statement')

const statement = computed(() => data.value)

function formatSignedCents(cents: number): string {
  const { formatCents: format } = useFormatters()
  const formatted = format(Math.abs(cents), true)
  return cents < 0 ? `-${formatted}` : `+${formatted}`
}
</script>

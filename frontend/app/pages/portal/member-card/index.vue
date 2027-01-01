<template>
  <section class="space-y-6">
    <header>
      <h1 class="text-2xl font-semibold text-base-content">{{ $t('portal.memberCard.title') }}</h1>
      <p class="mt-2 text-sm text-base-content/65">{{ $t('portal.memberCard.subtitle') }}</p>
    </header>

    <AppAlert v-if="error" tone="error" :dismissible="false">
      {{ $t('portal.memberCard.loadError') }}
      <template #action>
        <button
          type="button"
          class="btn btn-outline btn-error btn-sm"
          @click="refresh()"
        >
          {{ $t('portal.memberCard.retry') }}
        </button>
      </template>
    </AppAlert>

    <div
      v-if="pending && !card"
      class="rounded-box border border-base-content/10 bg-base-100 p-10 text-center text-sm text-base-content/65"
      aria-busy="true"
    >
      <span class="loading loading-spinner loading-md text-primary"></span>
      <p class="mt-3">{{ $t('portal.memberCard.loading') }}</p>
    </div>

    <div
      v-else-if="card"
      class="mx-auto max-w-md overflow-hidden rounded-box border border-base-content/10 bg-base-100 shadow-md"
    >
      <div class="bg-primary px-6 py-5 text-primary-content">
        <div class="flex items-center gap-3">
          <span class="icon-[tabler--certificate] size-8"></span>
          <div>
            <p class="text-xs uppercase tracking-wide opacity-80">
              {{ $t('portal.memberCard.cardLabel') }}
            </p>
            <p class="text-lg font-semibold">{{ card.unit.name }}</p>
          </div>
        </div>
      </div>

      <div class="space-y-4 px-6 py-5">
        <div>
          <p class="text-xs uppercase tracking-wide text-base-content/55">
            {{ $t('portal.memberCard.membershipNumber') }}
          </p>
          <p class="mt-1 font-mono text-xl font-bold tracking-wider text-base-content">
            {{ card.membership_number }}
          </p>
        </div>

        <div class="grid grid-cols-2 gap-4">
          <div>
            <p class="text-xs uppercase tracking-wide text-base-content/55">
              {{ $t('portal.memberCard.statusLabel') }}
            </p>
            <span class="badge badge-sm mt-1" :class="statusBadgeClass(card.status)">
              {{ $t(statusLabelKey(card.status)) }}
            </span>
          </div>
          <div>
            <p class="text-xs uppercase tracking-wide text-base-content/55">
              {{ $t('portal.memberCard.joinedAt') }}
            </p>
            <p class="mt-1 text-sm font-medium text-base-content">
              {{ card.joined_at ? formatDateMedium(card.joined_at) : $t('portal.memberCard.notInformed') }}
            </p>
          </div>
        </div>

        <div>
          <p class="text-xs uppercase tracking-wide text-base-content/55">
            {{ $t('portal.memberCard.unitLocation') }}
          </p>
          <p class="mt-1 text-sm font-medium text-base-content">
            {{ card.unit.city }} / {{ card.unit.state }}
          </p>
        </div>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import { useApiFetch } from '~/composables/useApi'
import { useFormatters } from '~/composables/useFormatters'
import type { MemberStatus, PortalMemberCard } from '~/types/domain'

defineOptions({ name: 'PortalMemberCardIndexPage' })
definePageMeta({ layout: 'portal' })

const { formatDateMedium } = useFormatters()

const { data, pending, error, refresh } = useApiFetch<PortalMemberCard>('/portal/member-card')

const card = computed(() => data.value)

const MEMBER_STATUS_LABEL_KEYS: Record<MemberStatus, string> = {
  Pending: 'portal.memberCard.status.Pending',
  Active: 'portal.memberCard.status.Active',
  Delinquent: 'portal.memberCard.status.Delinquent',
  Suspended: 'portal.memberCard.status.Suspended',
  Terminated: 'portal.memberCard.status.Terminated',
}

function statusLabelKey(status: MemberStatus): string {
  return MEMBER_STATUS_LABEL_KEYS[status] ?? 'portal.memberCard.status.Unknown'
}

const MEMBER_STATUS_BADGE_CLASSES: Record<MemberStatus, string> = {
  Pending: 'badge-warning badge-soft',
  Active: 'badge-success badge-soft',
  Delinquent: 'badge-error badge-soft',
  Suspended: 'badge-error badge-soft',
  Terminated: 'badge-ghost',
}

function statusBadgeClass(status: MemberStatus): string {
  return MEMBER_STATUS_BADGE_CLASSES[status] ?? 'badge-ghost'
}
</script>

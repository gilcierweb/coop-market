<template>
  <section class="space-y-6">
    <header>
      <h1 class="text-2xl font-semibold text-base-content">{{ $t('portal.surplus.title') }}</h1>
      <p class="mt-2 text-sm text-base-content/65">{{ $t('portal.surplus.subtitle') }}</p>
    </header>

    <AppAlert v-if="error" tone="error" :dismissible="false">
      {{ $t('portal.surplus.loadError') }}
      <template #action>
        <button
          type="button"
          class="btn btn-outline btn-error btn-sm"
          @click="refresh()"
        >
          {{ $t('portal.surplus.retry') }}
        </button>
      </template>
    </AppAlert>

    <div
      v-if="pending && !estimate"
      class="rounded-box border border-base-content/10 bg-base-100 p-10 text-center text-sm text-base-content/65"
      aria-busy="true"
    >
      <span class="loading loading-spinner loading-md text-primary"></span>
      <p class="mt-3">{{ $t('portal.surplus.loading') }}</p>
    </div>

    <template v-else-if="estimate">
      <p class="text-sm text-base-content/55">
        {{
          $t('portal.surplus.periodRange', {
            start: formatDate(estimate.period_start),
            end: formatDate(estimate.period_end),
          })
        }}
      </p>

      <div class="grid gap-4 sm:grid-cols-3">
        <div class="rounded-box border border-base-content/10 bg-base-100 p-5 shadow-sm">
          <p class="text-xs uppercase tracking-wide text-base-content/55">
            {{ $t('portal.surplus.yourVolume') }}
          </p>
          <p class="mt-1 text-2xl font-bold text-base-content">
            {{ formatCents(estimate.member_volume_cents, true) }}
          </p>
        </div>
        <div class="rounded-box border border-base-content/10 bg-base-100 p-5 shadow-sm">
          <p class="text-xs uppercase tracking-wide text-base-content/55">
            {{ $t('portal.surplus.unitVolume') }}
          </p>
          <p class="mt-1 text-2xl font-bold text-base-content">
            {{ formatCents(estimate.unit_total_volume_cents, true) }}
          </p>
        </div>
        <div class="rounded-box border border-base-content/10 bg-base-100 p-5 shadow-sm">
          <p class="text-xs uppercase tracking-wide text-base-content/55">
            {{ $t('portal.surplus.yourShare') }}
          </p>
          <p class="mt-1 text-2xl font-bold text-base-content">
            <span v-if="sharePercent !== null">{{ sharePercent.toFixed(1) }}%</span>
            <span v-else>{{ $t('portal.surplus.notAvailable') }}</span>
          </p>
        </div>
      </div>

      <div
        v-if="sharePercent === null"
        class="rounded-box border border-base-content/10 bg-base-100 p-10 text-center"
      >
        <span class="icon-[tabler--coins] mx-auto size-14 text-base-content/25"></span>
        <h2 class="mt-3 text-lg font-semibold">{{ $t('portal.surplus.noVolumeTitle') }}</h2>
        <p class="mx-auto mt-2 max-w-md text-sm text-base-content/65">
          {{ $t('portal.surplus.noVolumeDescription') }}
        </p>
      </div>

      <div v-else class="rounded-box border border-base-content/10 bg-base-100 p-5 shadow-sm">
        <h2 class="text-base font-semibold">{{ $t('portal.surplus.estimateTitle') }}</h2>

        <div class="mt-4 space-y-2">
          <label class="label-text font-semibold" for="surplus-hypothetical">
            {{ $t('portal.surplus.hypotheticalLabel') }}
          </label>
          <input
            id="surplus-hypothetical"
            v-model="hypotheticalRaw"
            type="text"
            inputmode="decimal"
            :placeholder="$t('portal.surplus.hypotheticalPlaceholder')"
            class="input input-bordered w-full max-w-xs"
          />
        </div>

        <p v-if="hypotheticalRaw.trim() && hypotheticalCents === null" class="mt-3 text-sm text-error">
          {{ $t('portal.surplus.invalidAmount') }}
        </p>
        <p v-else-if="estimatedCents !== null" class="mt-3 text-2xl font-bold text-success">
          {{ formatCents(estimatedCents, true) }}
        </p>

        <p class="mt-3 text-xs text-base-content/55">
          {{ $t('portal.surplus.estimateNote') }}
        </p>
      </div>
    </template>
  </section>
</template>

<script setup lang="ts">
import { useApiFetch } from '~/composables/useApi'
import { useFormatters } from '~/composables/useFormatters'
import type { PortalSurplusEstimate } from '~/types/domain'
import {
  estimateSurplusCents,
  memberSharePercent,
  parseAmountToCents,
} from '~/utils/portal-surplus'

defineOptions({ name: 'PortalSurplusIndexPage' })
definePageMeta({ layout: 'portal' })

const { formatCents, formatDate } = useFormatters()

const { data, pending, error, refresh } = useApiFetch<PortalSurplusEstimate>(
  '/portal/surpluses/estimate',
)

const estimate = computed(() => data.value)

const hypotheticalRaw = ref('')

const sharePercent = computed(() => {
  if (!estimate.value) return null
  return memberSharePercent(
    estimate.value.member_volume_cents,
    estimate.value.unit_total_volume_cents,
  )
})

const hypotheticalCents = computed(() => parseAmountToCents(hypotheticalRaw.value))

const estimatedCents = computed(() => {
  if (!estimate.value || hypotheticalCents.value === null) return null
  return estimateSurplusCents(
    hypotheticalCents.value,
    estimate.value.member_volume_cents,
    estimate.value.unit_total_volume_cents,
  )
})
</script>
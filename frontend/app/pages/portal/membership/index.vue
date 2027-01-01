<template>
  <section class="space-y-6">
    <header>
      <h1 class="text-2xl font-semibold text-base-content">
        {{ $t('portal.membership.applyTitle') }}
      </h1>
      <p class="mt-2 text-sm text-base-content/65">
        {{ $t('portal.membership.applySubtitle') }}
      </p>
    </header>

    <AppAlert v-if="pendingRequest" tone="info" :dismissible="false">
      {{ $t('portal.membership.pendingNotice') }}
    </AppAlert>

    <AppAlert v-else-if="approvedRequest" tone="success" :dismissible="false">
      {{ $t('portal.membership.approvedNotice') }}
    </AppAlert>

    <template v-else>
      <AppAlert v-if="rejectionReason" tone="error" :dismissible="false">
        {{ $t('portal.membership.rejectedNotice') }}
        <span class="mt-1 block text-sm italic">"{{ rejectionReason }}"</span>
      </AppAlert>

      <div class="rounded-box border border-base-content/10 bg-base-100 p-6">
        <AppAlert v-if="submitError" tone="error" class="mb-4">
          {{ submitError }}
        </AppAlert>

        <form class="space-y-4" @submit.prevent="submit">
          <div>
            <label class="label-text font-semibold" for="membershipUnit">
              {{ $t('portal.membership.unitLabel') }}
            </label>
            <select
              id="membershipUnit"
              v-model="form.unitId"
              class="select mt-2 w-full"
              :class="{ 'select-error': errors.unitId }"
            >
              <option value="" disabled>
                {{ $t('portal.membership.unitPlaceholder') }}
              </option>
              <option v-for="unit in units ?? []" :key="unit.id" :value="unit.id">
                {{ unit.name }} ({{ unit.city }}/{{ unit.state }})
              </option>
            </select>
            <p v-if="errors.unitId" class="mt-1 text-sm text-error">
              {{ fieldError('unitId') }}
            </p>
          </div>

          <div>
            <label class="label-text font-semibold" for="membershipFullName">
              {{ $t('portal.membership.fullNameLabel') }}
            </label>
            <input
              id="membershipFullName"
              v-model="form.fullName"
              type="text"
              class="input mt-2 w-full"
              :class="{ 'input-error': errors.fullName }"
            />
            <p v-if="errors.fullName" class="mt-1 text-sm text-error">
              {{ fieldError('fullName') }}
            </p>
          </div>

          <div>
            <label class="label-text font-semibold" for="membershipPhone">
              {{ $t('portal.membership.phoneLabel') }}
            </label>
            <input
              id="membershipPhone"
              v-model="form.phone"
              type="tel"
              class="input mt-2 w-full"
              :class="{ 'input-error': errors.phone }"
            />
            <p v-if="errors.phone" class="mt-1 text-sm text-error">
              {{ fieldError('phone') }}
            </p>
          </div>

          <div>
            <label class="label-text font-semibold" for="membershipMessage">
              {{ $t('portal.membership.messageLabel') }}
            </label>
            <textarea
              id="membershipMessage"
              v-model="form.message"
              class="textarea mt-2 w-full"
              rows="4"
            ></textarea>
          </div>

          <div class="flex justify-end">
            <button type="submit" class="btn btn-primary" :disabled="submitting">
              <span v-if="submitting" class="loading loading-spinner loading-sm"></span>
              {{ $t('portal.membership.submit') }}
            </button>
          </div>
        </form>
      </div>
    </template>
  </section>
</template>

<script setup lang="ts">
import { useApi, useApiFetch } from '~/composables/useApi'
import type { MembershipRequest, Unit } from '~/types/domain'
import {
  validateMembershipApplication,
  type MembershipApplicationErrors,
} from '~/utils/portal-membership'

// Unique component name: NuxtPage collects keepalive page names globally.
defineOptions({ name: 'PortalMembershipIndexPage' })

definePageMeta({ layout: 'portal' })

const { t } = useI18n()
const api = useApi()
const toast = useToast()

const { data: units } = useApiFetch<Unit[]>('/portal/catalog/units')
const {
  data: requests,
  refresh: refreshRequests,
} = useApiFetch<MembershipRequest[]>('/portal/membership-requests')

const form = reactive({ unitId: '', fullName: '', phone: '', message: '' })
const errors = ref<MembershipApplicationErrors>({})
const submitting = ref(false)
const submitError = ref('')

const pendingRequest = computed(() =>
  (requests.value ?? []).find((request) => request.status === 'Pending'),
)
const approvedRequest = computed(() =>
  (requests.value ?? []).find((request) => request.status === 'Approved'),
)
const rejectionReason = computed(() => {
  const rejected = (requests.value ?? []).filter((request) => request.status === 'Rejected')
  // The list arrives newest first (created_at DESC), so the first rejected row
  // carries the latest decision the candidate should see.
  return rejected.length ? (rejected[0].rejection_reason ?? '') : ''
})

function fieldError(field: keyof MembershipApplicationErrors) {
  const code = errors.value[field]
  return code ? t(`portal.membership.validation.${code}`) : ''
}

async function submit() {
  if (submitting.value) return

  errors.value = validateMembershipApplication({
    unitId: form.unitId,
    fullName: form.fullName,
    phone: form.phone,
  })
  if (Object.keys(errors.value).length > 0) return

  submitting.value = true
  submitError.value = ''

  try {
    await api.post('/portal/membership-requests', {
      body: {
        unit_id: form.unitId,
        full_name: form.fullName.trim(),
        phone: form.phone.trim() || null,
        message: form.message.trim() || null,
      },
    })
    toast.success(t('portal.membership.submittedToast'))
    form.unitId = ''
    form.fullName = ''
    form.phone = ''
    form.message = ''
    await refreshRequests()
  } catch (error) {
    const normalized = error as {
      data?: { error?: { message?: string } }
      message?: string
    }
    submitError.value =
      normalized.data?.error?.message
      || normalized.message
      || t('portal.membership.submitError')
    toast.error(submitError.value)
  } finally {
    submitting.value = false
  }
}
</script>
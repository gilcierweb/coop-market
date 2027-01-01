<template>
  <section class="space-y-6">
    <header>
      <h1 class="text-2xl font-semibold text-base-content">{{ $t('portal.notifications.title') }}</h1>
      <p class="mt-2 text-sm text-base-content/65">{{ $t('portal.notifications.subtitle') }}</p>
    </header>

    <AppAlert v-if="error" tone="error" :dismissible="false">
      {{ $t('portal.notifications.loadError') }}
      <template #action>
        <button
          type="button"
          class="btn btn-outline btn-error btn-sm"
          @click="refresh()"
        >
          {{ $t('portal.notifications.retry') }}
        </button>
      </template>
    </AppAlert>

    <div
      v-if="pending && notifications.length === 0"
      class="rounded-box border border-base-content/10 bg-base-100 p-10 text-center text-sm text-base-content/65"
      aria-busy="true"
    >
      <span class="loading loading-spinner loading-md text-primary"></span>
      <p class="mt-3">{{ $t('portal.notifications.loading') }}</p>
    </div>

    <div
      v-else-if="notifications.length === 0 && !error"
      class="rounded-box border border-base-content/10 bg-base-100 p-10 text-center"
    >
      <span class="icon-[tabler--bell-off] mx-auto size-14 text-base-content/25"></span>
      <h2 class="mt-3 text-lg font-semibold">{{ $t('portal.notifications.emptyTitle') }}</h2>
      <p class="mx-auto mt-2 max-w-md text-sm text-base-content/65">
        {{ $t('portal.notifications.emptyDescription') }}
      </p>
    </div>

    <ul v-else class="space-y-3">
      <li
        v-for="item in notifications"
        :key="item.id"
        class="rounded-box border p-4 shadow-sm sm:p-5"
        :class="item.status === 'Read'
          ? 'border-base-content/10 bg-base-100'
          : 'border-primary/25 bg-primary/5'"
      >
        <div class="flex items-start justify-between gap-3">
          <div class="min-w-0 space-y-1">
            <div class="flex flex-wrap items-center gap-2">
              <p class="text-sm font-semibold text-base-content">{{ item.title }}</p>
              <span
                v-if="item.status !== 'Read'"
                class="badge badge-primary badge-sm"
              >
                {{ $t('portal.notifications.unread') }}
              </span>
            </div>
            <p class="text-sm text-base-content/70">{{ item.body }}</p>
            <p class="text-xs text-base-content/50">
              {{ $t('portal.notifications.receivedAt', { date: formatDateTime(item.created_at) }) }}
            </p>
          </div>

          <button
            v-if="item.status !== 'Read'"
            type="button"
            class="btn btn-text btn-sm shrink-0"
            :disabled="markingId === item.id"
            @click="markReadAndTrack(item.id)"
          >
            <span
              v-if="markingId === item.id"
              class="loading loading-spinner loading-xs"
              aria-hidden="true"
            ></span>
            <span v-else class="icon-[tabler--check] size-4"></span>
            {{ $t('portal.notifications.markRead') }}
          </button>
        </div>
      </li>
    </ul>
  </section>
</template>

<script setup lang="ts">
import { useFormatters } from '~/composables/useFormatters'
import { usePortalNotifications } from '~/composables/usePortalNotifications'

defineOptions({ name: 'PortalNotificationsIndexPage' })
definePageMeta({ layout: 'portal' })

const { notifications, pending, error, refresh, markRead } = usePortalNotifications()
const { formatDateTime } = useFormatters()

const markingId = ref<string | null>(null)

async function markReadAndTrack(id: string) {
  markingId.value = id
  try {
    await markRead(id)
  } finally {
    markingId.value = null
  }
}
</script>

import { useApi, useApiFetch } from '~/composables/useApi'
import type { PortalNotification } from '~/types/domain'

/**
 * Shared read model for the member portal notifications. The navbar bell and
 * the notifications page both consume this so the fetch, the unread count and
 * the mark-read mutation live in one place instead of drifting apart. The
 * fetch is keyed so Nuxt deduplicates the request across both consumers.
 */
export function usePortalNotifications() {
  const { data, pending, error, refresh } = useApiFetch<PortalNotification[]>(
    '/portal/notifications',
    { key: 'portal-notifications' },
  )

  const api = useApi()

  const notifications = computed<PortalNotification[]>(() => data.value ?? [])
  const unreadCount = computed(
    () => notifications.value.filter((item) => item.status !== 'Read').length,
  )

  async function markRead(id: string) {
    await api.post<PortalNotification>(`/portal/notifications/${id}/read`)
    await refresh()
  }

  return { notifications, unreadCount, pending, error, refresh, markRead }
}

<template>
  <header class="navbar border-b border-base-content/10 bg-base-100 px-4 lg:px-6">
    <div class="flex w-full items-center justify-between">
      <div class="flex items-center gap-3">
        <button
          type="button"
          class="btn btn-square btn-text lg:hidden"
          :aria-label="$t('portal.navbar.openMenu')"
          @click="sidebarOpen = true"
        >
          <span class="icon-[tabler--menu-2] size-5"></span>
        </button>
        <div class="min-w-0">
          <p class="truncate text-sm font-semibold text-base-content">{{ appName }}</p>
          <p class="truncate text-xs text-base-content/60">{{ $t('portal.navbar.subtitle') }}</p>
        </div>
      </div>

      <div class="navbar-end items-center gap-2">
        <NuxtLink
          :to="localePath('/portal/notifications')"
          class="indicator rounded-md transition-transform duration-150 hover:scale-105 focus-visible:outline-2 focus-visible:outline-primary"
          :aria-label="$t('portal.navbar.notifications')"
        >
          <ClientOnly>
            <span
              v-if="unreadCount > 0"
              class="indicator-item badge badge-error rounded-full font-bold"
              aria-hidden="true"
            >
              {{ unreadCount > 99 ? '99+' : unreadCount }}
            </span>
          </ClientOnly>
          <span
            class="border-error bg-error/10 grid place-items-center rounded-md border p-3"
          >
            <span class="icon-[tabler--bell] text-error size-5"></span>
          </span>
          <span class="sr-only">{{ $t('portal.navbar.notifications') }}</span>
        </NuxtLink>

        <button
          type="button"
          class="indicator rounded-md transition-transform duration-150 hover:scale-105 focus-visible:outline-2 focus-visible:outline-primary"
          :aria-label="$t('portal.navbar.cart')"
          aria-haspopup="dialog"
          aria-expanded="false"
          aria-controls="portal-cart-drawer"
          data-overlay="#portal-cart-drawer"
        >
          <ClientOnly>
            <span
              v-if="cart.itemsCount > 0"
              class="indicator-item badge badge-primary rounded-full font-bold"
              aria-hidden="true"
            >
              {{ cart.itemsCount > 99 ? '99+' : cart.itemsCount }}
            </span>
          </ClientOnly>
          <span
            class="border-primary bg-primary/10 grid place-items-center rounded-md border p-3"
          >
            <span class="icon-[tabler--shopping-cart] text-primary size-5"></span>
          </span>
          <span class="sr-only">{{ $t('portal.navbar.cart') }}</span>
        </button>

        <ThemeToggle />
        <LanguageSwitcher />

        <!-- The subject, its role and the way out travel together: a loose
             email, a loose role label and a permanent logout button spent the
             bar on three controls and squeezed it on a phone. The menu keeps
             the same information, named in the language of the viewer.

             The whole menu is client-only: the refresh cookie is scoped to
             /api/v1/auth, so a page navigation request carries no session and
             SSR cannot know the subject. Rendering the identity-dependent menu
             on the server too would hydrate a mismatch (generic fallback on
             the server, real subject on the client); the cart badge already
             follows this same ClientOnly pattern. -->
        <ClientOnly>
        <div class="dropdown relative inline-flex [--offset:21]" data-allow-mismatch="class">
          <button
            id="portal-profile-dropdown"
            type="button"
            class="dropdown-toggle avatar"
            aria-haspopup="menu"
            aria-expanded="false"
            :aria-label="$t('portal.navbar.userMenu')"
          >
            <span
              class="bg-primary text-primary-content rounded-field flex size-9.5 items-center justify-center text-sm font-semibold"
            >
              {{ initials }}
            </span>
          </button>
          <ul
            class="dropdown-menu dropdown-open:opacity-100 hidden w-full max-w-75 space-y-0.5"
            data-allow-mismatch="class"
            role="menu"
            aria-orientation="vertical"
            aria-labelledby="portal-profile-dropdown"
            tabindex="-1"
          >
            <li class="dropdown-header mb-1 gap-4 px-5 pt-4.5 pb-3.5">
              <div class="avatar avatar-online-top">
                <div
                  class="bg-primary text-primary-content flex w-10 items-center justify-center rounded-full text-sm font-semibold"
                >
                  {{ initials }}
                </div>
              </div>
              <div>
                <h6 class="text-base-content mb-0.5 font-semibold">{{ userEmail }}</h6>
                <p class="text-base-content/80 font-medium">{{ rolesLabel }}</p>
              </div>
            </li>
            <li>
              <NuxtLink class="dropdown-item px-3" :to="localePath('/portal/dashboard')">
                <span class="icon-[tabler--layout-dashboard] size-5"></span>
                {{ $t('portal.navbar.dashboard') }}
              </NuxtLink>
            </li>
            <li>
              <NuxtLink class="dropdown-item px-3" :to="localePath('/portal/orders')">
                <span class="icon-[tabler--clipboard-list] size-5"></span>
                {{ $t('portal.navbar.orders') }}
              </NuxtLink>
            </li>
            <li>
              <NuxtLink class="dropdown-item px-3" :to="localePath('/portal/support')">
                <span class="icon-[tabler--headset] size-5"></span>
                {{ $t('portal.navbar.support') }}
              </NuxtLink>
            </li>
            <li v-if="authStore.isAdmin">
              <NuxtLink class="dropdown-item px-3" :to="localePath('/admin/dashboard')">
                <span class="icon-[tabler--shield] size-5"></span>
                {{ $t('admin.sidebar.admin') }}
              </NuxtLink>
            </li>
            <li>
              <NuxtLink class="dropdown-item px-3" :to="localePath('/')">
                <span class="icon-[tabler--home] size-5"></span>
                {{ $t('portal.navbar.backToSite') }}
              </NuxtLink>
            </li>
            <li class="dropdown-footer p-2 pt-1">
              <button
                type="button"
                class="btn btn-text btn-error btn-block h-11 justify-start px-3 font-normal"
                @click="logout"
              >
                <span class="icon-[tabler--logout] size-5"></span>
                {{ $t('portal.navbar.logout') }}
              </button>
            </li>
          </ul>
        </div>
        </ClientOnly>
      </div>
    </div>
  </header>
</template>

<script setup lang="ts">
const runtimeConfig = useRuntimeConfig()
const authStore = useAuthStore()
const cart = useCartStore()
const { unreadCount } = usePortalNotifications()
const localePath = useLocalePath()
const { t, te } = useI18n()
const sidebarState = useState('portal-sidebar-open', () => false)

const appName = computed(() => runtimeConfig.public.appName || 'Rust Nuxt Boilerplate')
const userEmail = computed(() => authStore.user?.email || t('portal.navbar.fallbackName'))
const initials = computed(() => userEmail.value.slice(0, 2).toUpperCase())

/**
 * The presentation label of the subject roles: a known role of the catalog
 * names itself in the language of the viewer, an unknown one keeps its slug
 * rather than rendering a missing key or inventing a translation. The
 * existence check reads `te`, not a comparison of the answer: a translate
 * function answers the key itself when it is missing, and that answer is the
 * label of a role the locale simply does not know yet.
 */
const rolesLabel = computed(() => {
  const roles = authStore.user?.roles ?? []
  if (roles.length === 0) return ''
  return roles
    .map((role: string) => {
      const key = `portal.navbar.roles.${role}`
      return te(key) ? t(key) : role
    })
    .join(' / ')
})

const sidebarOpen = computed({
  get: () => sidebarState.value,
  set: (value: boolean) => {
    sidebarState.value = value
  },
})

async function logout() {
  await authStore.logout()
}
</script>

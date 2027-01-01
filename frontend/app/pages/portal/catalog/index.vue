<template>
  <section class="space-y-6">
    <header class="rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5">
      <h1 class="text-2xl font-semibold text-base-content">{{ $t('portal.catalog.title') }}</h1>
      <p class="mt-2 text-sm text-base-content/65">{{ $t('portal.catalog.subtitle') }}</p>
    </header>

    <div class="rounded-box border border-base-content/10 bg-base-100 p-4 shadow-sm sm:p-5">
      <form class="flex flex-col gap-3 lg:flex-row lg:items-center" @submit.prevent="submitSearch">
        <div class="relative flex-1">
          <label for="catalog-search" class="sr-only">{{ $t('portal.catalog.searchPlaceholder') }}</label>
          <input
            id="catalog-search"
            v-model="searchInput"
            type="search"
            class="input input-bordered w-full"
            :placeholder="$t('portal.catalog.searchPlaceholder')"
          >
        </div>

        <div class="grid flex-1 grid-cols-1 gap-3 sm:grid-cols-2 lg:max-w-md">
          <div>
            <label for="catalog-category" class="sr-only">{{ $t('portal.catalog.categoryLabel') }}</label>
            <select
              id="catalog-category"
              :value="categoryId"
              class="select select-bordered w-full"
              @change="onCategoryChange"
            >
              <option value="">{{ $t('portal.catalog.allCategories') }}</option>
              <option v-for="category in categories ?? []" :key="category.id" :value="category.id">
                {{ category.name }}
              </option>
            </select>
          </div>

          <div v-if="(units ?? []).length > 1">
            <label for="catalog-unit" class="sr-only">{{ $t('portal.catalog.unitLabel') }}</label>
            <select
              id="catalog-unit"
              :value="unitId || resolvedUnitId"
              class="select select-bordered w-full"
              @change="onUnitChange"
            >
              <option value="">{{ $t('portal.catalog.defaultUnit') }}</option>
              <option v-for="unit in units ?? []" :key="unit.id" :value="unit.id">
                {{ unit.name }} - {{ unit.city }}
              </option>
            </select>
          </div>
        </div>

        <div class="flex gap-2">
          <button type="submit" class="btn btn-primary flex-1 lg:flex-none">
            {{ $t('portal.catalog.searchButton') }}
          </button>
          <button
            v-if="hasActiveFilters"
            type="button"
            class="btn btn-ghost"
            @click="clearFilters"
          >
            {{ $t('portal.catalog.clearFilters') }}
          </button>
        </div>
      </form>
    </div>

    <div ref="listSection" class="scroll-mt-6">
      <div v-if="error" class="alert alert-error">
        <span>{{ $t('portal.catalog.loadError') }}</span>
        <button type="button" class="btn btn-sm btn-ghost" @click="refresh()">
          {{ $t('portal.catalog.retry') }}
        </button>
      </div>

      <div
        v-if="pending && products.length === 0"
        class="rounded-box border border-base-content/10 bg-base-100 p-10 text-center text-sm text-base-content/65"
        aria-busy="true"
      >
        {{ $t('portal.catalog.loading') }}
      </div>

      <div
        v-else-if="products.length === 0 && !error"
        class="rounded-box border border-base-content/10 bg-base-100 p-10 text-center"
      >
        <h2 class="text-lg font-semibold">{{ $t('portal.catalog.emptyTitle') }}</h2>
        <p class="mt-2 text-sm text-base-content/65">{{ $t('portal.catalog.emptyDescription') }}</p>
        <button
          v-if="hasActiveFilters"
          type="button"
          class="btn btn-ghost btn-sm mt-4"
          @click="clearFilters"
        >
          {{ $t('portal.catalog.clearFilters') }}
        </button>
      </div>

      <div
        v-if="products.length > 0"
        class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-4"
      >
        <article
          v-for="product in products"
          :key="product.id"
          class="card card-compact group overflow-hidden border border-base-content/10 bg-base-100 shadow-sm transition-shadow hover:shadow-md"
        >
          <NuxtLink
            :to="localePath(`/portal/catalog/${product.id}`)"
            class="block focus-visible:outline-2 focus-visible:outline-primary"
            :aria-label="product.name"
          >
            <figure class="flex h-36 items-center justify-center bg-base-200">
              <span class="icon-[tabler--package] size-12 text-base-content/25 transition-transform group-hover:scale-105"></span>
            </figure>
          </NuxtLink>

          <div class="card-body gap-2 p-4">
            <NuxtLink
              :to="localePath(`/portal/catalog/${product.id}`)"
              class="focus-visible:outline-2 focus-visible:outline-primary"
            >
              <h2 class="line-clamp-2 min-h-10 text-sm font-semibold leading-5 text-base-content">
                {{ product.name }}
              </h2>
            </NuxtLink>

            <div class="flex flex-wrap items-center gap-2">
              <span class="badge badge-ghost badge-sm">
                {{ $t(unitLabelKey(product.unit_of_measure)) }}
              </span>
              <span
                class="badge badge-sm"
                :class="product.available ? 'badge-success badge-soft' : 'badge-error badge-soft'"
              >
                {{ product.available ? $t('portal.catalog.inStock') : $t('portal.catalog.outOfStock') }}
              </span>
            </div>

            <div class="mt-auto flex items-end justify-between gap-2 pt-1">
              <div class="min-w-0">
                <p class="truncate text-lg font-bold text-primary">
                  {{ formatCents(memberPrice(product), true) }}
                </p>
                <p class="truncate text-xs text-base-content/50 line-through">
                  {{ formatCents(product.market_price_cents, true) }}
                </p>
              </div>
              <span class="badge badge-success shrink-0">
                {{ $t('portal.catalog.discountBadge', { percent: product.discount_percent }) }}
              </span>
            </div>

            <div class="mt-2 flex items-center gap-2">
              <NuxtLink
                :to="localePath(`/portal/catalog/${product.id}`)"
                class="btn btn-outline btn-sm flex-1"
              >
                {{ $t('portal.catalog.viewDetails') }}
              </NuxtLink>
              <button
                type="button"
                class="btn btn-primary btn-sm flex-1"
                :disabled="!product.available"
                :aria-label="$t('portal.cart.addProduct', { name: product.name })"
                @click="addToCart(product)"
              >
                <span class="icon-[tabler--cart-plus] size-4"></span>
                {{ $t('portal.cart.add') }}
              </button>
            </div>
          </div>
        </article>
      </div>
    </div>

    <nav
      v-if="pagination && pagination.total_pages > 1"
      class="flex items-center justify-center gap-4"
      :aria-label="$t('portal.catalog.paginationLabel')"
    >
      <button
        type="button"
        class="btn btn-sm"
        :disabled="!pagination.has_prev"
        @click="goToPage(page - 1)"
      >
        {{ $t('portal.catalog.previousPage') }}
      </button>
      <span class="text-sm text-base-content/70" aria-live="polite">
        {{ $t('portal.catalog.pageInfo', { page: pagination.page, totalPages: pagination.total_pages }) }}
      </span>
      <button
        type="button"
        class="btn btn-sm"
        :disabled="!pagination.has_next"
        @click="goToPage(page + 1)"
      >
        {{ $t('portal.catalog.nextPage') }}
      </button>
    </nav>
  </section>
</template>

<script setup lang="ts">
import { useApiFetch } from '~/composables/useApi'
import type { CatalogProduct, CatalogProductPage, Category, Unit } from '~/types/domain'
import { buildCatalogQuery, unitLabelKey } from '~/utils/catalog'

defineOptions({ name: 'PortalCatalogIndexPage' })
definePageMeta({ layout: 'portal' })

const PAGE_SIZE = 12

const localePath = useLocalePath()
const { formatCents } = useFormatters()
const { t } = useI18n()
const cart = useCartStore()
const toast = useToast()

function addToCart(product: CatalogProduct) {
  cart.addProduct(product, 1)
  toast.success(t('portal.cart.addedToast', { name: product.name }))
}

const searchInput = ref('')
const appliedSearch = ref('')
const categoryId = ref('')
const unitId = ref('')
const page = ref(1)
const listSection = ref<HTMLElement | null>(null)

const { data: units } = useApiFetch<Unit[]>('/portal/catalog/units')
const { data: categories } = useApiFetch<Category[]>('/portal/catalog/categories')

const catalogQuery = computed(() =>
  buildCatalogQuery({
    unitId: unitId.value || undefined,
    categoryId: categoryId.value || undefined,
    search: appliedSearch.value || undefined,
    page: page.value,
    perPage: PAGE_SIZE,
  }),
)

const catalogPath = computed(() => {
  const searchParams = new URLSearchParams(
    Object.entries(catalogQuery.value).map(([key, value]) => [key, String(value)]),
  )
  return `/portal/catalog/products?${searchParams.toString()}`
})

const {
  data: productsPage,
  pending,
  error,
  refresh,
} = useApiFetch<CatalogProductPage>(() => catalogPath.value)

const products = computed<CatalogProduct[]>(() => productsPage.value?.data ?? [])
const pagination = computed(() => productsPage.value?.pagination)
const hasActiveFilters = computed(
  () => Boolean(appliedSearch.value || categoryId.value || unitId.value),
)
// The server resolves the default unit while the selector shows its
// "default" option; reflect that id without forcing an extra request.
const resolvedUnitId = computed(() => productsPage.value?.unit_id ?? '')

// Reset to page 1 in the same update as the filter change, so a stale
// high-page request cannot race the reset request.
function onCategoryChange(event: Event) {
  categoryId.value = (event.target as HTMLSelectElement).value
  page.value = 1
}

function onUnitChange(event: Event) {
  unitId.value = (event.target as HTMLSelectElement).value
  page.value = 1
}

function memberPrice(product: CatalogProduct): number {
  return product.member_price_cents ?? product.market_price_cents
}

function submitSearch() {
  appliedSearch.value = searchInput.value
  page.value = 1
}

function clearFilters() {
  searchInput.value = ''
  appliedSearch.value = ''
  categoryId.value = ''
  unitId.value = ''
  page.value = 1
}

function goToPage(nextPage: number) {
  const totalPages = pagination.value?.total_pages ?? 1
  if (nextPage < 1 || nextPage > totalPages || nextPage === page.value) return
  page.value = nextPage
  listSection.value?.scrollIntoView({ behavior: 'smooth', block: 'start' })
}
</script>

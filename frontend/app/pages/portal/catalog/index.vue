<template>
  <section class="space-y-5 sm:space-y-6">
    <div class="flex flex-col gap-1.5">
      <h1 class="text-2xl font-extrabold tracking-tight text-base-content sm:text-3xl">
        {{ $t('portal.catalog.title') }}
      </h1>
      <p class="max-w-2xl text-sm leading-relaxed text-base-content/70 sm:text-base">
        {{ $t('portal.catalog.subtitle') }}
      </p>
    </div>

    <div class="rounded-box border border-base-content/10 bg-base-100 p-4 shadow-sm sm:p-5">
      <form
        class="flex flex-col gap-3 xl:flex-row xl:items-center"
        @submit.prevent="submitSearch"
      >
        <div class="relative flex-1">
          <label for="catalog-search" class="sr-only">{{ $t('portal.catalog.searchPlaceholder') }}</label>
          <span
            class="icon-[tabler--search] pointer-events-none absolute start-3.5 top-1/2 size-4.5 -translate-y-1/2 text-base-content/45"
            aria-hidden="true"
          ></span>
          <input
            id="catalog-search"
            v-model="searchInput"
            type="search"
            class="input input-bordered w-full ps-10"
            :placeholder="$t('portal.catalog.searchPlaceholder')"
          >
        </div>

        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:w-[27rem] xl:shrink-0">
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

        <div class="flex gap-2 xl:shrink-0">
          <button type="submit" class="btn btn-primary flex-1 px-6 xl:flex-none">
            <span class="icon-[tabler--search] size-4.5" aria-hidden="true"></span>
            {{ $t('portal.catalog.searchButton') }}
          </button>
          <button
            v-if="hasActiveFilters"
            type="button"
            class="btn btn-ghost"
            @click="clearFilters"
          >
            <span class="icon-[tabler--x] size-4.5" aria-hidden="true"></span>
            <span class="hidden sm:inline">{{ $t('portal.catalog.clearFilters') }}</span>
          </button>
        </div>
      </form>
    </div>

    <div ref="listSection" class="scroll-mt-6">
      <div v-if="error" role="alert" class="alert alert-error">
        <span class="icon-[tabler--alert-circle] size-5 shrink-0" aria-hidden="true"></span>
        <span class="text-sm">{{ $t('portal.catalog.loadError') }}</span>
        <button
          type="button"
          class="btn btn-outline btn-error btn-sm ms-auto"
          @click="refresh()"
        >
          {{ $t('portal.catalog.retry') }}
        </button>
      </div>

      <div v-if="pending && products.length === 0">
        <p class="sr-only" role="status">{{ $t('portal.catalog.loading') }}</p>
        <div
          class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-4"
          aria-hidden="true"
        >
          <div
            v-for="skeletonIndex in 8"
            :key="skeletonIndex"
            class="overflow-hidden rounded-box border border-base-content/10 bg-base-100"
          >
            <div class="h-40 animate-pulse bg-base-200"></div>
            <div class="space-y-3 p-4">
              <div class="h-4 w-4/5 animate-pulse rounded bg-base-200"></div>
              <div class="h-3 w-2/5 animate-pulse rounded bg-base-200"></div>
              <div class="flex gap-2 pt-1">
                <div class="h-10 flex-1 animate-pulse rounded-field bg-base-200"></div>
                <div class="h-10 flex-1 animate-pulse rounded-field bg-base-200"></div>
              </div>
            </div>
          </div>
        </div>
      </div>

      <div
        v-else-if="products.length === 0 && !error"
        class="rounded-box border border-dashed border-base-content/25 bg-base-100 px-6 py-14 text-center"
      >
        <span class="mx-auto flex size-16 items-center justify-center rounded-full bg-primary/10 text-primary">
          <span class="icon-[tabler--package] size-8" aria-hidden="true"></span>
        </span>
        <h2 class="mt-4 text-lg font-bold text-base-content">{{ $t('portal.catalog.emptyTitle') }}</h2>
        <p class="mx-auto mt-1.5 max-w-sm text-sm leading-relaxed text-base-content/70">
          {{ $t('portal.catalog.emptyDescription') }}
        </p>
        <button
          v-if="hasActiveFilters"
          type="button"
          class="btn btn-primary btn-sm mt-5"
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
          class="group flex flex-col overflow-hidden rounded-box border border-base-content/10 bg-base-100 shadow-sm transition-all duration-200 hover:-translate-y-0.5 hover:border-primary/30 hover:shadow-lg hover:shadow-primary/5"
        >
          <NuxtLink
            :to="localePath(`/portal/catalog/${product.id}`)"
            class="block focus-visible:outline-2 focus-visible:outline-primary"
            :aria-label="product.name"
          >
            <PortalProductVisual
              :name="product.name"
              :category-name="categoryNameFor(product)"
              variant="card"
            />
          </NuxtLink>

          <div class="flex flex-1 flex-col gap-2.5 p-4">
            <NuxtLink
              :to="localePath(`/portal/catalog/${product.id}`)"
              class="rounded-md focus-visible:outline-2 focus-visible:outline-primary"
            >
              <h2
                class="line-clamp-2 min-h-10 text-sm font-semibold leading-5 text-base-content transition-colors group-hover:text-primary"
              >
                {{ product.name }}
              </h2>
            </NuxtLink>

            <div class="flex flex-wrap items-center gap-1.5">
              <span class="badge badge-ghost badge-sm font-semibold">
                {{ $t(unitLabelKey(product.unit_of_measure)) }}
              </span>
              <span
                class="badge badge-soft badge-sm gap-1 font-semibold"
                :class="product.available ? 'badge-success' : 'badge-error'"
              >
                <span class="size-1.5 rounded-full bg-current" aria-hidden="true"></span>
                {{ product.available ? $t('portal.catalog.inStock') : $t('portal.catalog.outOfStock') }}
              </span>
            </div>

            <div class="mt-auto flex items-end justify-between gap-2 pt-1">
              <div class="min-w-0">
                <p class="truncate text-xl font-extrabold tracking-tight text-primary tabular-nums">
                  {{ formatCents(memberPrice(product), true) }}
                </p>
                <p class="mt-0.5 truncate text-xs text-base-content/55 line-through tabular-nums">
                  {{ formatCents(product.market_price_cents, true) }}
                </p>
              </div>
              <span
                v-if="product.discount_percent > 0"
                class="badge badge-success badge-sm shrink-0 font-bold tabular-nums"
              >
                {{ $t('portal.catalog.discountBadge', { percent: product.discount_percent }) }}
              </span>
            </div>

            <div class="mt-1 flex items-center gap-2 border-t border-base-content/5 pt-3">
              <NuxtLink
                :to="localePath(`/portal/catalog/${product.id}`)"
                class="btn btn-outline btn-primary btn-sm min-h-10 flex-1 gap-1.5"
              >
                <span class="icon-[tabler--eye] size-4" aria-hidden="true"></span>
                {{ $t('portal.catalog.viewDetails') }}
              </NuxtLink>
              <button
                type="button"
                class="btn btn-primary btn-sm min-h-10 flex-1 gap-1.5"
                :disabled="!product.available"
                :aria-label="$t('portal.cart.addProduct', { name: product.name })"
                @click="addToCart(product)"
              >
                <span class="icon-[tabler--cart-plus] size-4" aria-hidden="true"></span>
                {{ $t('portal.cart.add') }}
              </button>
            </div>
          </div>
        </article>
      </div>
    </div>

    <nav
      v-if="pagination && pagination.total_pages > 1"
      class="flex flex-col items-center justify-between gap-3 sm:flex-row"
      :aria-label="$t('portal.catalog.paginationLabel')"
    >
      <p
        class="order-2 text-xs text-base-content/65 sm:order-1 sm:text-sm"
        aria-live="polite"
      >
        {{ $t('portal.catalog.pageInfo', { page: pagination.page, totalPages: pagination.total_pages }) }}
      </p>
      <div class="order-1 flex w-full items-center justify-between gap-2 sm:order-2 sm:w-auto sm:justify-end">
        <button
          type="button"
          class="btn btn-outline btn-sm min-h-10 gap-1"
          :disabled="!pagination.has_prev"
          @click="goToPage(page - 1)"
        >
          <span class="icon-[tabler--chevron-left] size-4" aria-hidden="true"></span>
          {{ $t('portal.catalog.previousPage') }}
        </button>
        <button
          type="button"
          class="btn btn-outline btn-sm min-h-10 gap-1"
          :disabled="!pagination.has_next"
          @click="goToPage(page + 1)"
        >
          {{ $t('portal.catalog.nextPage') }}
          <span class="icon-[tabler--chevron-right] size-4" aria-hidden="true"></span>
        </button>
      </div>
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

const categoryNameById = computed(() => {
  const categoryMap = new Map<string, string>()
  for (const category of categories.value ?? []) {
    categoryMap.set(category.id, category.name)
  }
  return categoryMap
})

function categoryNameFor(product: CatalogProduct): string | null {
  return categoryNameById.value.get(product.category_id) ?? null
}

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

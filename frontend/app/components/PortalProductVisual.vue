<template>
  <div
    aria-hidden="true"
    class="pv-root relative flex shrink-0 items-center justify-center overflow-hidden bg-base-200 text-primary"
    :class="rootClass"
  >
    <template v-if="variant !== 'line'">
      <span class="pv-glow" aria-hidden="true"></span>
      <span class="pv-dots" aria-hidden="true"></span>
      <span
        class="pv-tile relative flex items-center justify-center rounded-2xl bg-base-100 text-primary shadow-sm ring-1 ring-base-content/10"
        :class="tileClass"
      >
        <span :class="[iconClass, iconSizeClass]" aria-hidden="true"></span>
      </span>
    </template>
    <span v-else class="flex size-full items-center justify-center">
      <span :class="[iconClass, 'size-6']" aria-hidden="true"></span>
    </span>
  </div>
</template>

<script setup lang="ts">
/**
 * Branded placeholder for catalog products, which have no image field in
 * the public API. The icon is chosen from category and product-name
 * keywords so the grid reads as a curated market rather than 51 identical
 * empty boxes. Every icon class is written as a full literal below so the
 * Tailwind scanner generates it; dynamic string construction would not.
 */
const props = withDefaults(
  defineProps<{
    name: string
    categoryName?: string | null
    variant?: 'card' | 'detail' | 'line'
  }>(),
  {
    categoryName: null,
    variant: 'card',
  },
)

const ICON_CLASSES = {
  baby: 'icon-[tabler--baby-bottle]',
  bakery: 'icon-[tabler--bread]',
  basket: 'icon-[tabler--basket]',
  cleaning: 'icon-[tabler--spray]',
  dairy: 'icon-[tabler--milk]',
  drinks: 'icon-[tabler--bottle]',
  eggs: 'icon-[tabler--egg]',
  frozen: 'icon-[tabler--snowflake]',
  grains: 'icon-[tabler--wheat]',
  health: 'icon-[tabler--first-aid-kit]',
  home: 'icon-[tabler--home]',
  hygiene: 'icon-[tabler--bath]',
  meat: 'icon-[tabler--meat]',
  oil: 'icon-[tabler--droplet]',
  pet: 'icon-[tabler--paw]',
  produce: 'icon-[tabler--carrot]',
  stationery: 'icon-[tabler--notebook]',
  sweets: 'icon-[tabler--cookie]',
  fallback: 'icon-[tabler--package]',
} as const

type IconKey = keyof typeof ICON_CLASSES

const KEYWORD_RULES: Array<{ key: IconKey; words: string[] }> = [
  { key: 'pet', words: ['pet', 'cachorro', 'cachorra', 'gato', 'gata', 'racao', 'cao'] },
  { key: 'baby', words: ['infantil', 'bebe', 'fralda', 'papinha', 'leite po'] },
  { key: 'health', words: ['saude', 'bem estar', 'remedio', 'vitamina', 'curativo', 'farmacia'] },
  { key: 'cleaning', words: ['limpeza', 'detergente', 'sabao', 'desinfetante', 'sanitaria', 'lustra movel', 'amaciante', 'agua sanitaria', 'multiuso'] },
  { key: 'hygiene', words: ['higiene', 'sabonete', 'shampoo', 'condicionador', 'papel higienico', 'pasta de dente', 'escova dental', 'desodorante'] },
  { key: 'produce', words: ['hortifruti', 'fruta', 'verdura', 'legume', 'banana', 'maca', 'laranja', 'tomate', 'cebola', 'batata', 'alface', 'cenoura', 'alho', 'limao', 'mamao', 'melancia', 'uva', 'abacate', 'cheiro verde'] },
  { key: 'bakery', words: ['padaria', 'pao', 'croissant', 'bolo', 'torrada'] },
  { key: 'dairy', words: ['laticinio', 'leite', 'queijo', 'iogurte', 'manteiga', 'requeijao', 'creme de leite', 'mussarela'] },
  { key: 'eggs', words: ['ovo', 'ovos'] },
  { key: 'meat', words: ['carne', 'frios', 'frio', 'frango', 'bovina', 'suina', 'peixe', 'aves', 'linguica', 'presunto', 'salsicha'] },
  { key: 'drinks', words: ['bebida', 'suco', 'refrigerante', 'agua', 'cafe', 'cha', 'cerveja', 'vinho', 'refrigerante', 'guarana'] },
  { key: 'frozen', words: ['congelado', 'congelados', 'sorvete', 'gelado', 'picole'] },
  { key: 'sweets', words: ['doce', 'doces', 'sobremesa', 'chocolate', 'bala', 'biscoito', 'bolacha', 'acucar', 'açucar', 'guloseima'] },
  { key: 'stationery', words: ['papelaria', 'caderno', 'caneta', 'lapis', 'envelope', 'borracha'] },
  { key: 'oil', words: ['oleo', 'azeite', 'tempero', 'sal', 'condimento', 'molho', 'vinagre'] },
  { key: 'grains', words: ['cereal', 'graos', 'grao', 'arroz', 'feijao', 'macarrao', 'farinha', 'aveia', 'milho', 'trigo', 'lentilha', 'grao de bico'] },
  { key: 'home', words: ['casa', 'utilidade', 'utilidades', 'cozinha', 'domestico', 'domestica'] },
  { key: 'basket', words: ['mercearia', 'mantimento', 'cesta basica', 'enlatado', 'enlatados', 'conserva'] },
]

function normalize(value: string): string {
  return value
    .toLowerCase()
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
}

const iconKey = computed<IconKey>(() => {
  const haystack = normalize(`${props.categoryName ?? ''} ${props.name}`)
  for (const rule of KEYWORD_RULES) {
    if (rule.words.some((word) => haystack.includes(word))) {
      return rule.key
    }
  }
  return 'fallback'
})

const iconClass = computed(() => ICON_CLASSES[iconKey.value])

const rootClass = computed(() => {
  if (props.variant === 'line') return 'size-12 rounded-xl bg-primary/10'
  if (props.variant === 'detail') return 'min-h-72 rounded-box sm:min-h-[24rem]'
  return 'h-40 w-full'
})

const tileClass = computed(() => {
  if (props.variant === 'detail') return 'size-28 rounded-[1.75rem] sm:size-36'
  return 'size-20 rounded-2xl'
})

const iconSizeClass = computed(() => {
  if (props.variant === 'detail') return 'size-14 sm:size-20'
  return 'size-9'
})
</script>

<style scoped>
.pv-dots {
  position: absolute;
  inset: 0;
  background-image: radial-gradient(
    circle,
    color-mix(in oklab, var(--color-base-content) 13%, transparent) 1px,
    transparent 1.5px
  );
  background-size: 18px 18px;
  mask-image: radial-gradient(120% 120% at 50% 28%, black 35%, transparent 100%);
}

.pv-glow {
  position: absolute;
  inset: 0;
  background: radial-gradient(
    85% 70% at 50% 12%,
    color-mix(in oklab, var(--color-primary) 15%, transparent),
    transparent 72%
  );
}
</style>

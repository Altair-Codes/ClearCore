<script setup lang="ts">
interface Props {
  size?: number
}

withDefaults(defineProps<Props>(), {
  size: 22,
})
</script>

<template>
  <svg
    :width="size"
    :height="size"
    viewBox="0 0 24 24"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    aria-hidden="true"
  >
    <rect
      x="2.5"
      y="2.5"
      width="19"
      height="19"
      rx="5.5"
      stroke="var(--brand-accent)"
      stroke-width="1.75"
    />
    <path
      d="M15.75 8.5A4.75 4.75 0 1 0 15.75 15.5"
      stroke="currentColor"
      stroke-width="1.9"
      stroke-linecap="round"
    />
    <circle cx="15.75" cy="12" r="1.5" fill="var(--brand-accent)" />
  </svg>
</template>

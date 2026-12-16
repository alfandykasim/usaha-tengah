<script setup lang="ts">
import { Moon, Sun } from '@lucide/vue'
import { computed } from 'vue'
import { aturBahasa, aturTema, bahasa, t, tema } from '@/lib/tampilan'

// Sakelar ringkas di bilah atas: tema terang/gelap dan bahasa ID/EN. "Ikuti sistem" tetap di Keamanan akun.
// shortcut: dari "Ikuti sistem", perubahan tema OS baru terbaca setelah tema diganti; cukup untuk sakelar.
const gelap = computed(() => tema.value === 'gelap' || (tema.value === 'sistem' && typeof matchMedia === 'function' && matchMedia('(prefers-color-scheme: dark)').matches))
</script>

<template>
  <div class="flex items-center gap-2">
    <button
      type="button"
      role="switch"
      :aria-checked="gelap"
      :aria-label="t('Mode gelap')"
      :title="t('Mode gelap')"
      data-testid="sakelar-tema"
      class="relative inline-flex h-8 w-14 shrink-0 items-center rounded-full border bg-muted p-0.5 transition-colors hover:border-foreground/30 focus-visible:outline-2 focus-visible:outline-offset-2"
      @click="aturTema(gelap ? 'terang' : 'gelap')"
    >
      <Sun :size="14" class="absolute left-2 text-muted-foreground" aria-hidden="true" />
      <Moon :size="14" class="absolute right-2 text-muted-foreground" aria-hidden="true" />
      <span class="relative z-10 grid size-6 place-items-center rounded-full bg-background shadow-sm transition-transform duration-200 motion-reduce:transition-none" :class="gelap && 'translate-x-6'">
        <Moon v-if="gelap" :size="14" class="text-indigo-400" aria-hidden="true" />
        <Sun v-else :size="14" class="text-amber-500" aria-hidden="true" />
      </span>
    </button>
    <button
      type="button"
      role="switch"
      :aria-checked="bahasa === 'en'"
      aria-label="English"
      :title="t('Bahasa')"
      data-testid="sakelar-bahasa"
      class="relative inline-flex h-8 w-16 shrink-0 items-center rounded-full border bg-muted p-0.5 text-[11px] font-semibold transition-colors hover:border-foreground/30 focus-visible:outline-2 focus-visible:outline-offset-2"
      @click="aturBahasa(bahasa === 'en' ? 'id' : 'en')"
    >
      <span class="absolute inset-y-0.5 left-0.5 w-7 rounded-full bg-background shadow-sm transition-transform duration-200 motion-reduce:transition-none" :class="bahasa === 'en' && 'translate-x-7.5'" aria-hidden="true" />
      <span class="relative z-10 w-7 text-center" :class="bahasa === 'id' ? 'text-foreground' : 'text-muted-foreground'" aria-hidden="true">ID</span>
      <span class="relative z-10 w-7 text-center" :class="bahasa === 'en' ? 'text-foreground' : 'text-muted-foreground'" aria-hidden="true">EN</span>
    </button>
  </div>
</template>

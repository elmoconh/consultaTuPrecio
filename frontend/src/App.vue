<script setup lang="ts">
import LeerCodigo from './views/scanner/components/LeerCodigo.vue'
import Catalogo from './views/catalogo/components/Catalogo.vue'
import { ref } from 'vue'

const activeTab = ref('catalogo')
</script>

<template>
  <div class="app-container">
    <div class="header">
      <h1>Consulta de precios</h1>
      <p>Escanea un producto o búscalo en el catálogo.</p>
    </div>

    <div class="tabs">
      <button 
        :class="{ active: activeTab === 'catalogo' }" 
        @click="activeTab = 'catalogo'"
        class="tab-btn"
      >
        Buscar productos
      </button>
      <button 
        :class="{ active: activeTab === 'lector' }" 
        @click="activeTab = 'lector'"
        class="tab-btn"
      >
        Escanear código
      </button>
    </div>

    <div class="content">
      <LeerCodigo v-if="activeTab === 'lector'" />
      <Catalogo v-else />
    </div>
  </div>
</template>

<style scoped>
.app-container {
  width: 100%;
  min-height: 100vh;
  background: var(--color-page);
}

.header {
  background-color: #31473d;
  color: white;
  padding: 20px;
  text-align: center;
  box-shadow: 0 2px 8px rgba(35, 51, 43, 0.12);
}

.header h1 {
  margin: 0;
  font-size: 32px;
  font-weight: bold;
  color: white;
}

.header p {
  margin: 8px 0 0;
  font-size: 18px;
  color: #e2e9e3;
}

.tabs {
  display: flex;
  justify-content: center;
  gap: 10px;
  padding: 16px 20px 12px;
  background-color: var(--color-page);
}

.tab-btn {
  padding: 12px 30px;
  border: 1px solid var(--color-border);
  background-color: transparent;
  color: var(--color-text);
  font-size: 16px;
  font-weight: bold;
  border-radius: 8px;
}

.tab-btn:hover {
  background-color: var(--color-surface);
}

.tab-btn.active {
  background-color: var(--color-surface);
  color: var(--color-primary-hover);
  border-color: var(--color-primary);
}

.tab-btn:focus-visible {
  outline-offset: 2px;
}

.content {
  padding: 20px;
  background-color: var(--color-surface);
  margin: 0 20px 20px;
  border: 1px solid var(--color-border);
  border-radius: 12px;
  box-shadow: 0 2px 8px rgba(35, 51, 43, 0.06);
  min-height: 500px;
}

@media (max-width: 600px) {
  .header h1 {
    font-size: 24px;
  }

  .tabs {
    flex-direction: column;
    gap: 5px;
  }

  .tab-btn {
    width: 100%;
  }

  .content {
    margin: 10px;
    padding: 10px;
  }
}
</style>

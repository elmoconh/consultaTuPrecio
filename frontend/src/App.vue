<script setup lang="ts">
import LeerCodigo from './views/scanner/components/LeerCodigo.vue'
import Catalogo from './views/catalogo/components/Catalogo.vue'
import { ref } from 'vue'

const activeTab = ref('lector')
</script>

<template>
  <div class="app-container">
    <div class="header">
      <h1>Gestor de Productos</h1>
    </div>

    <div class="tabs">
      <button 
        :class="{ active: activeTab === 'lector' }" 
        @click="activeTab = 'lector'"
        class="tab-btn"
      >
        📱 Escáner
      </button>
      <button 
        :class="{ active: activeTab === 'catalogo' }" 
        @click="activeTab = 'catalogo'"
        class="tab-btn"
      >
        📋 Catálogo
      </button>
    </div>

    <div class="content">
      <LeerCodigo v-show="activeTab === 'lector'" />
      <Catalogo v-show="activeTab === 'catalogo'" />
    </div>
  </div>
</template>

<style scoped>
.app-container {
  width: 100%;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
}

.header {
  background-color: rgba(0, 0, 0, 0.8);
  color: white;
  padding: 20px;
  text-align: center;
  box-shadow: 0 2px 10px rgba(0, 0, 0, 0.3);
}

.header h1 {
  margin: 0;
  font-size: 32px;
  font-weight: bold;
}

.tabs {
  display: flex;
  justify-content: center;
  gap: 10px;
  padding: 20px;
  background-color: rgba(0, 0, 0, 0.5);
}

.tab-btn {
  padding: 12px 30px;
  border: 2px solid white;
  background-color: transparent;
  color: black;
  font-size: 16px;
  font-weight: bold;
  border-radius: 25px;
  cursor: pointer;
  transition: all 0.3s;
}

.tab-btn:hover {
  background-color: rgba(255, 255, 255, 0.2);
  transform: translateY(-2px);
}

.tab-btn.active {
  background-color: white;
  color: #667eea;
}

.content {
  padding: 20px;
  background-color: white;
  margin: 20px;
  border-radius: 10px;
  box-shadow: 0 4px 20px rgba(0, 0, 0, 0.2);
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

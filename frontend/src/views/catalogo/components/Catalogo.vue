<template>
  <div class="catalogo-container">
    <h1>Catálogo de Productos</h1>
    <button class="btn-agregar" @click="abrirModalNuevoProducto">+ Agregar Producto</button>
    <div class="acciones-respaldo">
      <button type="button" @click="descargarRespaldo">Descargar copia de seguridad</button>
      <button type="button" @click="seleccionarArchivoRespaldo">Restaurar desde archivo</button>
      <input
        ref="archivoRespaldo"
        type="file"
        accept="application/json,.json"
        hidden
        @change="restaurarDesdeArchivo"
      >
    </div>
    <p class="ayuda-respaldo">Se guardan automáticamente las últimas 20 copias en este computador. Descarga una para guardarla en otro lugar.</p>
    <p v-if="mensaje" class="mensaje" :class="mensaje.tipo" :role="mensaje.tipo === 'error' ? 'alert' : 'status'">
      {{ mensaje.texto }}
    </p>

    <div class="busqueda-catalogo">
      <input v-model="busqueda" type="search" placeholder="Buscar por nombre, código, descripción o etiqueta">
      <div v-if="etiquetasDisponibles.length" class="filtros-etiquetas" aria-label="Filtrar por etiqueta">
        <button
          v-for="etiqueta in etiquetasDisponibles"
          :key="etiqueta"
          type="button"
          :class="{ seleccionada: etiquetaSeleccionada === etiqueta }"
          :aria-pressed="etiquetaSeleccionada === etiqueta"
          @click="alternarFiltroEtiqueta(etiqueta)"
        >{{ etiqueta }}</button>
      </div>
    </div>

    <div class="tabla-responsiva">
      <table class="tabla-productos">
        <thead>
          <tr>
            <th>Código</th>
            <th>Nombre</th>
            <th>Descripción</th>
            <th>Precio</th>
            <th>Etiquetas</th>
            <th>Acciones</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="producto in productosFiltrados" :key="producto.id">
            <td>{{ producto.codigo || 'Sin código' }}</td>
            <td>{{ producto.nombre }}</td>
            <td>{{ producto.descripcion }}</td>
            <td>{{ formatoPrecio(producto.precio) }}</td>
            <td><span v-for="etiqueta in producto.etiquetas" :key="etiqueta" class="etiqueta">{{ etiqueta }}</span></td>
            <td class="acciones">
              <button class="btn-editar" @click="editarProducto(producto.id)">Editar</button>
              <button class="btn-eliminar" @click="eliminarProductoCatalogo(producto.id)">Eliminar</button>
            </td>
          </tr>
          <tr v-if="productosFiltrados.length === 0">
            <td colspan="6" class="sin-resultados">No hay productos que coincidan con la búsqueda.</td>
          </tr>
        </tbody>
      </table>
    </div>

    <div v-if="isModalOpen" class="modal" @click.self="cerrarModalProducto">
      <div class="modal-content">
        <span class="close" @click="cerrarModalProducto">&times;</span>
        <h2>{{ codigoEditando ? 'Editar Producto' : 'Agregar Nuevo Producto' }}</h2>
        <form @submit.prevent="guardarProductoCatalogo">
          <label for="codigo-producto">Código de barras (opcional)</label>
          <input id="codigo-producto" v-model="form.codigo" type="text" placeholder="Código de barras (opcional)" :readonly="Boolean(codigoEditando)">
          <label for="nombre-producto">Nombre</label>
          <input id="nombre-producto" v-model="form.nombre" type="text" required>
          <label for="descripcion-producto">Descripción</label>
          <input id="descripcion-producto" v-model="form.descripcion" type="text" required>
          <label for="precio-producto">Precio en pesos</label>
          <input id="precio-producto" v-model.number="form.precio" type="number" min="0" step="1" required>
          <label for="etiquetas-producto">Buscar y agregar etiquetas</label>
          <div class="entrada-etiqueta">
            <input
              id="etiquetas-producto"
              v-model="etiquetaPendiente"
              type="search"
              placeholder="Buscar etiqueta existente o escribir una nueva"
              @keydown.enter.prevent="seleccionarOcrearEtiqueta"
            >
          </div>
          <div class="selector-etiquetas" aria-label="Etiquetas disponibles">
            <button
              v-for="etiqueta in etiquetasFiltradas"
              :key="etiqueta"
              type="button"
              :disabled="tieneEtiqueta(etiqueta)"
              @click="seleccionarEtiqueta(etiqueta)"
            >{{ etiqueta }}</button>
            <button
              v-if="puedeCrearEtiqueta"
              type="button"
              :disabled="guardandoEtiqueta"
              @click="crearEtiquetaNueva"
            >+ Crear etiqueta «{{ etiquetaPendiente.trim() }}»</button>
            <span v-if="etiquetasFiltradas.length === 0 && !puedeCrearEtiqueta">No hay etiquetas disponibles.</span>
          </div>
          <div v-if="form.etiquetas.length" class="etiquetas-formulario">
            <button
              v-for="etiqueta in form.etiquetas"
              :key="etiqueta"
              type="button"
              :aria-label="`Quitar etiqueta ${etiqueta}`"
              @click="quitarEtiqueta(etiqueta)"
            >{{ etiqueta }} ×</button>
          </div>
          <button type="submit" :disabled="guardandoProducto">
            {{ guardandoProducto ? 'Guardando…' : codigoEditando ? 'Guardar cambios' : 'Guardar producto' }}
          </button>
        </form>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { createProduct, createTag, deleteProduct, downloadBackup, loadProducts, loadTags, restoreBackup, updateProduct, type Product, type ProductInput } from '@/services/productService'

const productosData = ref<Product[]>([])
const codigoEditando = ref<string | null>(null)
const isModalOpen = ref(false)
const busqueda = ref('')
const etiquetaSeleccionada = ref<string | null>(null)
const etiquetaPendiente = ref('')
const guardandoEtiqueta = ref(false)
const guardandoProducto = ref(false)
const etiquetasDisponibles = ref<string[]>([])
const archivoRespaldo = ref<HTMLInputElement | null>(null)
const mensaje = ref<{ texto: string; tipo: 'exito' | 'error' } | null>(null)
const form = ref({
  codigo: '',
  nombre: '',
  descripcion: '',
  precio: 0,
  etiquetas: [] as string[],
})

const etiquetasOrdenadas = computed(() => [...etiquetasDisponibles.value].sort((a, b) => a.localeCompare(b, 'es')))
const etiquetasFiltradas = computed(() => {
  const termino = normalizarTexto(etiquetaPendiente.value.trim())
  return etiquetasOrdenadas.value.filter((etiqueta) => normalizarTexto(etiqueta).includes(termino))
})
const etiquetaYaExiste = computed(() => etiquetasDisponibles.value.some(
  (etiqueta) => normalizarTexto(etiqueta) === normalizarTexto(etiquetaPendiente.value.trim()),
))
const puedeCrearEtiqueta = computed(() => Boolean(etiquetaPendiente.value.trim()) && !etiquetaYaExiste.value)

const productosFiltrados = computed(() => {
  const termino = normalizarTexto(busqueda.value.trim())
  return productosData.value.filter((producto) => {
    const coincideBusqueda = !termino || normalizarTexto([
      producto.codigo ?? '',
      producto.nombre,
      producto.descripcion,
      ...producto.etiquetas,
    ].join(' ')).includes(termino)
    const coincideEtiqueta = !etiquetaSeleccionada.value || producto.etiquetas.includes(etiquetaSeleccionada.value)
    return coincideBusqueda && coincideEtiqueta
  })
})

function normalizarTexto(texto: string) {
  return texto.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLocaleLowerCase('es')
}

function formatoPrecio(precio: number) {
  return new Intl.NumberFormat('es-CL', {
    style: 'currency',
    currency: 'CLP',
    maximumFractionDigits: 0,
  }).format(precio)
}

function mostrarMensaje(texto: string, tipo: 'exito' | 'error') {
  mensaje.value = { texto, tipo }
}

function resetForm() {
  form.value = {
    codigo: '',
    nombre: '',
    descripcion: '',
    precio: 0,
    etiquetas: [],
  }
  etiquetaPendiente.value = ''
}

async function cargarDatosCatalogo() {
  try {
    await recargarDatosCatalogo()
  } catch (error) {
    console.error('Error al cargar datos:', error)
    mostrarMensaje('No se pudo conectar con la aplicación. Comprueba que esté iniciada e inténtalo de nuevo.', 'error')
  }
}

async function recargarDatosCatalogo() {
  const [productos, etiquetas] = await Promise.all([loadProducts(), loadTags()])
  productosData.value = productos
  etiquetasDisponibles.value = etiquetas
}

function abrirModalNuevoProducto() {
  codigoEditando.value = null
  resetForm()
  isModalOpen.value = true
}

function editarProducto(id: string) {
  const producto = productosData.value.find((p) => p.id === id)
  if (!producto) return

  codigoEditando.value = id
  form.value = {
    codigo: producto.codigo ?? '',
    nombre: producto.nombre,
    descripcion: producto.descripcion,
    precio: producto.precio,
    etiquetas: [...producto.etiquetas],
  }
  isModalOpen.value = true
}

function alternarFiltroEtiqueta(etiqueta: string) {
  etiquetaSeleccionada.value = etiquetaSeleccionada.value === etiqueta ? null : etiqueta
}

function tieneEtiqueta(etiqueta: string) {
  return form.value.etiquetas.some((actual) => normalizarTexto(actual) === normalizarTexto(etiqueta))
}

function seleccionarEtiqueta(etiqueta: string) {
  if (!tieneEtiqueta(etiqueta)) {
    form.value.etiquetas.push(etiqueta)
  }
  etiquetaPendiente.value = ''
}

async function seleccionarOcrearEtiqueta() {
  const coincidencia = etiquetasDisponibles.value.find(
    (etiqueta) => normalizarTexto(etiqueta) === normalizarTexto(etiquetaPendiente.value.trim()),
  )
  if (coincidencia) {
    seleccionarEtiqueta(coincidencia)
  } else {
    await crearEtiquetaNueva()
  }
}

async function crearEtiquetaNueva() {
  const nombre = etiquetaPendiente.value.trim()
  if (!nombre || !puedeCrearEtiqueta.value || guardandoEtiqueta.value) return

  guardandoEtiqueta.value = true
  try {
    etiquetasDisponibles.value = await createTag(nombre)
    const etiqueta = etiquetasDisponibles.value.find(
      (actual) => normalizarTexto(actual) === normalizarTexto(nombre),
    )
    if (etiqueta) seleccionarEtiqueta(etiqueta)
  } catch (error) {
    console.error('Error al guardar etiqueta:', error)
    mostrarMensaje(error instanceof Error ? error.message : 'No se pudo guardar la etiqueta.', 'error')
  } finally {
    guardandoEtiqueta.value = false
  }
}

function quitarEtiqueta(etiqueta: string) {
  form.value.etiquetas = form.value.etiquetas.filter((actual) => actual !== etiqueta)
}

function cerrarModalProducto() {
  isModalOpen.value = false
  codigoEditando.value = null
  resetForm()
}

async function guardarProductoCatalogo() {
  if (guardandoProducto.value) return

  const editando = codigoEditando.value !== null
  const producto: ProductInput = {
    codigo: form.value.codigo.trim() || null,
    nombre: form.value.nombre.trim(),
    descripcion: form.value.descripcion.trim(),
    precio: Number(form.value.precio),
    etiquetas: [...form.value.etiquetas],
  }

  try {
    guardandoProducto.value = true
    if (codigoEditando.value) {
      productosData.value = await updateProduct(codigoEditando.value, producto)
    } else {
      productosData.value = await createProduct(producto)
    }

    cerrarModalProducto()
    mostrarMensaje(editando ? 'Producto actualizado.' : 'Producto agregado.', 'exito')
  } catch (error) {
    console.error('Error:', error)
    mostrarMensaje(
      error instanceof Error && error.message !== 'Failed to fetch'
        ? error.message
        : 'No se pudo guardar el producto. Comprueba la conexión e inténtalo nuevamente.',
      'error',
    )
  } finally {
    guardandoProducto.value = false
  }
}

async function eliminarProductoCatalogo(id: string) {
  if (!confirm('¿Estás seguro de que quieres eliminar este producto?')) return

  try {
    productosData.value = await deleteProduct(id)
    mostrarMensaje('Producto eliminado.', 'exito')
  } catch (error) {
    console.error('Error:', error)
    mostrarMensaje(error instanceof Error ? error.message : 'No se pudo eliminar el producto.', 'error')
  }
}

function seleccionarArchivoRespaldo() {
  archivoRespaldo.value?.click()
}

async function descargarRespaldo() {
  try {
    const archivo = await downloadBackup()
    const url = URL.createObjectURL(archivo)
    const enlace = document.createElement('a')
    enlace.href = url
    enlace.download = `respaldo-productos-${new Date().toISOString().slice(0, 10)}.json`
    enlace.click()
    window.setTimeout(() => URL.revokeObjectURL(url), 1000)
    mostrarMensaje('Copia de seguridad descargada.', 'exito')
  } catch (error) {
    console.error('Error al descargar respaldo:', error)
    mostrarMensaje(error instanceof Error ? error.message : 'No se pudo descargar la copia de seguridad.', 'error')
  }
}

async function restaurarDesdeArchivo(event: Event) {
  const input = event.target as HTMLInputElement
  const archivo = input.files?.[0]
  if (!archivo) return

  if (!confirm('Restaurar esta copia reemplazará los productos actuales. ¿Deseas continuar?')) {
    input.value = ''
    return
  }

  try {
    const respaldo: unknown = JSON.parse(await archivo.text())
    await restoreBackup(respaldo)
    await recargarDatosCatalogo()
    mostrarMensaje('Copia restaurada. Los productos y las etiquetas están actualizados.', 'exito')
  } catch (error) {
    console.error('Error al restaurar respaldo:', error)
    mostrarMensaje(
      error instanceof Error && error.message !== 'Failed to fetch'
        ? error.message
        : 'No se pudo restaurar el archivo. Comprueba que sea una copia válida y que la aplicación esté activa.',
      'error',
    )
  } finally {
    input.value = ''
  }
}

onMounted(async () => {
  await cargarDatosCatalogo()
})
</script>

<style>
/* ==========================================
   1. FONDO GLOBAL Y CONTENEDORES
   ========================================== */


.catalogo-container {
    max-width: 1000px;
    height: 100%;
    margin: 0 auto;
    padding: 20px;
    color: var(--color-text);
    font-family: inherit;
    background-color: var(--color-surface);
}

.catalogo-container > h1 {
    text-align: center;
    color: var(--color-text);
    margin-bottom: 30px;
}

/* ==========================================
   2. BOTONES GENERALES
   ========================================== */
.btn-agregar {
    background-color: var(--color-primary);
    color: white;
    padding: 12px 20px;
    border: none;
    border-radius: 5px;
    cursor: pointer;
    font-weight: bold;
    font-size: 16px;
    margin-bottom: 20px;
    transition: background-color 0.3s;
}

.btn-agregar:hover {
    background-color: var(--color-primary-hover);
}

.acciones-respaldo {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    margin-bottom: 16px;
}

.acciones-respaldo button {
    padding: 10px 14px;
    border: 1px solid var(--color-border);
    border-radius: 5px;
    background: var(--color-surface);
    color: var(--color-primary-hover);
    cursor: pointer;
    font-weight: bold;
}

.acciones-respaldo button:hover {
    background: var(--color-surface-muted);
}

.ayuda-respaldo {
    margin: -8px 0 16px;
    color: var(--color-text-muted);
    font-size: 14px;
}

.mensaje {
    padding: 12px;
    border-radius: 5px;
}

.mensaje.exito {
    background: var(--color-success-bg);
    color: var(--color-success-text);
}

.mensaje.error {
    background: var(--color-error-bg);
    color: var(--color-error-text);
}

.btn-editar,
.btn-eliminar {
    padding: 10px 15px;
    border: none;
    border-radius: 5px;
    cursor: pointer;
    font-weight: bold;
    transition: opacity 0.3s;
    width: 100%;
}

.btn-editar {
    background-color: var(--color-primary);
    color: white;
}

.btn-editar:hover {
    background-color: var(--color-primary-hover);
}

.btn-eliminar {
    background-color: var(--color-danger);
    color: white;
}

.btn-eliminar:hover {
    background-color: var(--color-danger-hover);
}

/* ==========================================
   3. TABLA DE PRODUCTOS (BORDES SUAVES)
   ========================================== */
.tabla-responsiva {
    overflow-x: auto;
    box-shadow: 0 2px 6px rgba(35, 51, 43, 0.05);
    border-radius: 8px;
    width: 100%;
    border: 1px solid var(--color-border);
}

.tabla-productos {
    width: 100%;
    border-collapse: collapse;
    background: var(--color-surface);
}

.tabla-productos thead {
    background-color: var(--color-surface-muted);
}

/* Forzamos bordes limpios y visibles en celdas inyectadas dinámicamente */
.tabla-productos th,
.tabla-productos td {
    border: 1px solid var(--color-border) !important;
    padding: 15px;
    vertical-align: middle;
}

.tabla-productos th {
    text-align: left;
    font-weight: bold;
    color: var(--color-text);
}

.tabla-productos tbody tr:hover {
    background-color: var(--color-surface-muted);
}

.busqueda-catalogo {
    display: flex;
    flex-direction: column;
    gap: 12px;
    margin-bottom: 20px;
}

.busqueda-catalogo > input,
.entrada-etiqueta input {
    padding: 12px;
    border: 1px solid var(--color-border);
    border-radius: 5px;
    font: inherit;
    background: var(--color-surface);
    color: var(--color-text);
}

.filtros-etiquetas,
.etiquetas-formulario {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
}

.filtros-etiquetas button,
.etiquetas-formulario button {
    border: 0;
    border-radius: 16px;
    padding: 6px 12px;
    background: var(--color-tag-bg);
    color: var(--color-tag-text);
    cursor: pointer;
}

.filtros-etiquetas button.seleccionada {
    background: var(--color-primary);
    color: white;
}

.etiqueta {
    display: inline-block;
    margin: 2px;
    padding: 4px 9px;
    border-radius: 14px;
    background: var(--color-tag-bg);
    color: var(--color-tag-text);
    font-size: 12px;
}

.entrada-etiqueta {
    display: flex;
    gap: 8px;
}

.entrada-etiqueta input {
    flex: 1;
    min-width: 0;
}

.selector-etiquetas {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    max-height: 120px;
    overflow-y: auto;
}

.selector-etiquetas button {
    border: 0;
    border-radius: 16px;
    padding: 6px 12px;
    background: var(--color-tag-bg);
    color: var(--color-tag-text);
    cursor: pointer;
}

.selector-etiquetas button:disabled {
    opacity: 0.55;
    cursor: default;
}

.sin-resultados {
    text-align: center;
    color: var(--color-text-muted);
}

.acciones {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 120px;
    justify-content: center;
}

/* ==========================================
   4. MODALES Y FORMULARIOS
   ========================================== */
.modal {
    position: fixed;
    z-index: 1000;
    left: 0;
    top: 0;
    width: 100%;
    height: 100%;
    background-color: rgba(38, 53, 46, 0.42);
}

.modal-content {
    background-color: var(--color-surface);
    margin: 10% auto;
    padding: 30px;
    border-radius: 8px;
    width: 90%;
    max-width: 500px;
    box-shadow: 0 6px 20px rgba(35, 51, 43, 0.16);
}

.close {
    float: right;
    font-size: 28px;
    font-weight: bold;
    color: var(--color-text-muted);
    cursor: pointer;
}

.close:hover {
    color: var(--color-text);
}

.modal-content h2 {
    margin-top: 0;
    margin-bottom: 20px;
    color: var(--color-text);
}

.modal-content form {
    display: flex;
    flex-direction: column;
    gap: 15px;
}

.modal-content input {
    padding: 12px;
    border: 1px solid var(--color-border);
    border-radius: 5px;
    font-size: 14px;
    background: var(--color-surface);
    color: var(--color-text);
}

.modal-content input:focus {
    outline: none;
    border-color: var(--color-primary);
    box-shadow: 0 0 0 2px rgba(68, 107, 92, 0.16);
}

.modal-content button[type="submit"] {
    padding: 12px;
    background-color: var(--color-primary);
    color: white;
    border: none;
    border-radius: 5px;
    cursor: pointer;
    font-weight: bold;
    font-size: 16px;
    transition: background-color 0.3s;
}

.modal-content button[type="submit"]:hover {
    background-color: var(--color-primary-hover);
}

.modal-content button[type="submit"]:disabled {
    opacity: 0.65;
    cursor: wait;
}

.preview-img {
    width: 100%;
    height: 50%;
    object-fit: cover;
    border-radius: 5px;
    margin-top: 10px;
    margin-bottom: 10px;
}

/* ==========================================
   5. RESPONSIVE (PANTALLAS PEQUEÑAS)
   ========================================== */
@media (max-width: 600px) {
    .catalogo-container {
        padding: 10px;
    }

    .tabla-productos th,
    .tabla-productos td {
        padding: 10px;
        font-size: 12px;
    }

    .modal-content {
        width: 95%;
        margin: 20% auto;
    }

}
</style>
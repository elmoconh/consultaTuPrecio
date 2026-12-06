<template>
  <div class="container">
    <h1>Buscar producto</h1>
    <p class="ayuda-scanner">Escanea un código de barras o escríbelo manualmente si la cámara no está disponible.</p>
    <form class="busqueda-manual" @submit.prevent="buscarCodigoManual">
      <label for="codigo-manual">Buscar por código de barras</label>
      <div>
        <input id="codigo-manual" v-model="codigoManual" type="search" placeholder="Escribe o pega el código" required>
        <button type="submit">Buscar</button>
      </div>
    </form>
    <div id="reader" aria-label="Vista de la cámara"></div>
    <div id="result" role="status" aria-live="polite" :style="{ color: resultColor }">{{ resultText }}</div>
    <p v-if="mensaje" class="mensaje" :class="mensaje.tipo" :role="mensaje.tipo === 'error' ? 'alert' : 'status'">
      {{ mensaje.texto }}
    </p>

    <div v-if="scannedProduct" class="data-container">
      <h3>{{ scannedProduct.nombre }}</h3>
      <p><strong>Código:</strong> {{ scannedProduct.codigo }}</p>
      <p><strong>Descripción:</strong> {{ scannedProduct.descripcion }}</p>
      <p><strong>Precio:</strong> {{ formatoPrecio(scannedProduct.precio) }}</p>
      <p v-if="scannedProduct.etiquetas.length"><strong>Etiquetas:</strong> {{ scannedProduct.etiquetas.join(', ') }}</p>
      <div class="button-group">
        <button type="button" class="btn-delete" @click="eliminarProducto(scannedProduct.id)">Eliminar</button>
      </div>
    </div>

    <div v-else-if="pendingCode" class="data-container">
      <p class="no-encontrado">No encontramos este código en el catálogo.</p>
      <button type="button" class="btn-add" @click="agregarProductoNuevo(pendingCode)">Agregar este producto</button>
    </div>

    <div v-if="modalOpen" class="modal" @click.self="cerrarModal">
      <div class="modal-content">
        <span class="close" @click="cerrarModal">&times;</span>
        <h2>Agregar producto</h2>
        <form @submit.prevent="guardarProducto">
          <label for="codigo-nuevo">Código de barras</label>
          <input id="codigo-nuevo" v-model="form.codigo" type="text" readonly required>
          <label for="nombre-nuevo">Nombre</label>
          <input id="nombre-nuevo" v-model="form.nombre" type="text" required>
          <label for="descripcion-nuevo">Descripción</label>
          <input id="descripcion-nuevo" v-model="form.descripcion" type="text" required>
          <label for="precio-nuevo">Precio en pesos</label>
          <input id="precio-nuevo" v-model.number="form.precio" type="number" min="0" step="1" required>
          <label for="buscar-etiqueta-scanner">Etiquetas</label>
          <input
            id="buscar-etiqueta-scanner"
            v-model="etiquetaPendiente"
            type="search"
            placeholder="Buscar etiqueta o escribir una nueva"
            @keydown.enter.prevent="seleccionarOcrearEtiqueta"
          >
          <div class="tag-picker">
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
            >+ Crear «{{ etiquetaPendiente.trim() }}»</button>
          </div>
          <div v-if="form.etiquetas.length" class="selected-tags">
            <button
              v-for="etiqueta in form.etiquetas"
              :key="etiqueta"
              type="button"
              :aria-label="`Quitar etiqueta ${etiqueta}`"
              @click="quitarEtiqueta(etiqueta)"
            >{{ etiqueta }} ×</button>
          </div>
          <button type="submit">Guardar producto</button>
        </form>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { createProduct, createTag, deleteProduct, findProductByCode, loadProducts, loadTags, type Product, type ProductInput } from '@/services/productService'

const traduccionesScanner = [
  ['Idle', 'En espera'],
  ['Error', 'Error'],
  ['Permission', 'Permisos'],
  ['No Cameras', 'Sin cámaras'],
  ['Code Scanner', 'Lector de códigos'],
  ['Requesting camera permissions...', 'Solicitando permiso para usar la cámara...'],
  ['No camera found', 'No se encontró una cámara'],
  ['Stop Scanning', 'Detener escaneo'],
  ['Start Scanning', 'Iniciar escaneo'],
  ['Switch On Torch', 'Encender luz'],
  ['Switch Off Torch', 'Apagar luz'],
  ['Failed to turn on torch', 'No se pudo encender la luz'],
  ['Failed to turn off torch', 'No se pudo apagar la luz'],
  ['Launching Camera...', 'Iniciando cámara...'],
  ['Scan an Image File', 'Escanear desde una imagen'],
  ['Scan using camera directly', 'Volver a la cámara'],
  ['Select Camera', 'Seleccionar cámara'],
  ['Choose Image', 'Elegir imagen'],
  ['Choose Another', 'Elegir otra imagen'],
  ['No image choosen', 'Ninguna imagen seleccionada'],
  ['Or drop an image to scan', 'O arrastra una imagen aquí'],
  ['Or drop an image to scan (other files not supported)', 'O arrastra una imagen aquí (no se admiten otros archivos)'],
  ['Last Match:', 'Último código:'],
  ['Anonymous Camera', 'Cámara'],
] as const

const productosData = ref<Product[]>([])
const scannedProduct = ref<Product | null>(null)
const pendingCode = ref<string | null>(null)
const resultText = ref('Esperando código...')
const resultColor = ref('#56645d')
const codigoManual = ref('')
const mensaje = ref<{ texto: string; tipo: 'exito' | 'error' } | null>(null)
const modalOpen = ref(false)
const etiquetasDisponibles = ref<string[]>([])
const etiquetaPendiente = ref('')
const guardandoEtiqueta = ref(false)
let html5QrcodeScanner: { clear: () => Promise<void> } | null = null
let observadorScanner: MutationObserver | null = null
const form = ref({
  codigo: '',
  nombre: '',
  descripcion: '',
  precio: 0,
  etiquetas: [] as string[],
})

const etiquetasFiltradas = computed(() => {
  const termino = normalizarTexto(etiquetaPendiente.value.trim())
  return etiquetasDisponibles.value
    .filter((etiqueta) => normalizarTexto(etiqueta).includes(termino))
    .sort((a, b) => a.localeCompare(b, 'es'))
})
const etiquetaYaExiste = computed(() => etiquetasDisponibles.value.some(
  (etiqueta) => normalizarTexto(etiqueta) === normalizarTexto(etiquetaPendiente.value.trim()),
))
const puedeCrearEtiqueta = computed(() => Boolean(etiquetaPendiente.value.trim()) && !etiquetaYaExiste.value)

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

async function cargarDatos() {
  try {
    const [productos, etiquetas] = await Promise.all([loadProducts(), loadTags()])
    productosData.value = productos
    etiquetasDisponibles.value = etiquetas
  } catch (error) {
    console.error('Error al cargar datos:', error)
    mostrarMensaje('No se pudo conectar con la aplicación. Ciérrala y vuelve a iniciarla.', 'error')
  }
}

function buscarProducto(codigo: string) {
  return findProductByCode(productosData.value, codigo)
}

function procesarCodigo(codigo: string) {
  const producto = buscarProducto(codigo)
  codigoManual.value = codigo

  if (producto) {
    scannedProduct.value = producto
    pendingCode.value = null
    resultText.value = `Código encontrado: ${producto.codigo}`
    resultColor.value = '#355b48'
    return
  }

  scannedProduct.value = null
  pendingCode.value = codigo
  resultText.value = `No encontramos el código ${codigo}`
  resultColor.value = '#843f3a'
}

function buscarCodigoManual() {
  const codigo = codigoManual.value.trim()
  if (!codigo) return
  procesarCodigo(codigo)
}

function agregarProductoNuevo(codigo: string) {
  form.value.codigo = codigo
  modalOpen.value = true
}

function cerrarModal() {
  modalOpen.value = false
  form.value = {
    codigo: '',
    nombre: '',
    descripcion: '',
    precio: 0,
    etiquetas: [],
  }
  etiquetaPendiente.value = ''
}

function tieneEtiqueta(etiqueta: string) {
  return form.value.etiquetas.some((actual) => normalizarTexto(actual) === normalizarTexto(etiqueta))
}

function seleccionarEtiqueta(etiqueta: string) {
  if (!tieneEtiqueta(etiqueta)) form.value.etiquetas.push(etiqueta)
  etiquetaPendiente.value = ''
}

function quitarEtiqueta(etiqueta: string) {
  form.value.etiquetas = form.value.etiquetas.filter((actual) => actual !== etiqueta)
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

async function guardarProducto() {
  const nuevoProducto: ProductInput = {
    codigo: form.value.codigo.trim() || null,
    nombre: form.value.nombre.trim(),
    descripcion: form.value.descripcion.trim(),
    precio: Number(form.value.precio),
    etiquetas: [...form.value.etiquetas],
  }

  try {
    productosData.value = await createProduct(nuevoProducto)
    scannedProduct.value = null
    pendingCode.value = null
    cerrarModal()
    mostrarMensaje('Producto agregado correctamente.', 'exito')
  } catch (error) {
    console.error('Error:', error)
    mostrarMensaje(
      error instanceof Error && error.message !== 'Failed to fetch'
        ? error.message
        : 'No se pudo guardar el producto. Comprueba la conexión e inténtalo nuevamente.',
      'error',
    )
  }
}

async function eliminarProducto(id: string) {
  if (!confirm('¿Estás seguro de que quieres eliminar este producto?')) return

  try {
    productosData.value = await deleteProduct(id)
    scannedProduct.value = null
    pendingCode.value = null
    resultText.value = 'Producto eliminado'
    resultColor.value = '#56645d'
    mostrarMensaje('Producto eliminado correctamente.', 'exito')
  } catch (error) {
    console.error('Error:', error)
    mostrarMensaje(error instanceof Error ? error.message : 'No se pudo eliminar el producto.', 'error')
  }
}

function traducirInterfazScanner(contenedor: HTMLElement) {
  const traducirNodo = (nodo: Node) => {
    if (nodo.nodeType === Node.TEXT_NODE) {
      const textoOriginal = nodo.textContent ?? ''
      let textoTraducido = textoOriginal
      for (const [ingles, espanol] of traduccionesScanner) {
        textoTraducido = textoTraducido.split(ingles).join(espanol)
      }
      if (textoTraducido !== textoOriginal) nodo.textContent = textoTraducido
      return
    }

    nodo.childNodes.forEach(traducirNodo)
  }

  observadorScanner = new MutationObserver((mutaciones) => {
    for (const mutacion of mutaciones) {
      if (mutacion.type === 'characterData') traducirNodo(mutacion.target)
      mutacion.addedNodes.forEach(traducirNodo)
    }
  })
  observadorScanner.observe(contenedor, {
    childList: true,
    subtree: true,
    characterData: true,
  })
  traducirNodo(contenedor)
}

function inicializarScanner() {
  const reader = document.getElementById('reader')
  if (!reader) {
    console.error('No se encontró el contenedor de la cámara.')
    mostrarMensaje('No se pudo preparar el lector. Usa la búsqueda manual por código.', 'error')
    return
  }

  try {
    const scanner = new Html5QrcodeScanner('reader', {
      fps: 10,
      qrbox: { width: 300, height: 150 },
      rememberLastUsedCamera: true,
      aspectRatio: 1.777778,
    })
    html5QrcodeScanner = scanner

    scanner.render((decodedText: string) => {
      procesarCodigo(decodedText)
    }, (errorMessage: string) => {
      if (/NotAllowedError|NotFoundError|NotReadableError|permission|camera/i.test(errorMessage)) {
        mostrarMensaje('No se pudo iniciar la cámara. Usa la búsqueda manual por código.', 'error')
      }
    })
    traducirInterfazScanner(reader)
  } catch (error) {
    console.error('Error al iniciar cámara:', error)
    mostrarMensaje('No se pudo iniciar la cámara. Usa la búsqueda manual por código.', 'error')
  }
}

onBeforeUnmount(() => {
  observadorScanner?.disconnect()
  if (html5QrcodeScanner) {
    void html5QrcodeScanner.clear().catch((error: unknown) => {
      console.error('Error al detener la cámara:', error)
    })
  }
})

onMounted(async () => {
  await cargarDatos()
  inicializarScanner()
})
</script>

<style scoped>
.container {
    max-width: 900px;
    margin: 0 auto;
    padding: 20px;
    color: var(--color-text);
    font-family: inherit;
}

h1 {
    text-align: center;
    color: var(--color-text);
    margin-bottom: 30px;
}

#reader {
    width: 100%;
    height: 420px;
    margin-bottom: 20px;
    border-radius: 8px;
    overflow: hidden;
    box-shadow: 0 2px 8px rgba(35, 51, 43, 0.1);
    background: var(--color-surface-muted);
}

#reader :deep(video) {
    transform: scaleX(-1);
}

.ayuda-scanner {
    color: var(--color-text-muted);
    text-align: center;
}

.busqueda-manual {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-bottom: 16px;
}

.busqueda-manual > div {
    display: flex;
    gap: 8px;
}

.busqueda-manual input {
    flex: 1;
    min-width: 0;
    padding: 12px;
    border: 1px solid var(--color-border);
    border-radius: 5px;
    font: inherit;
    background: var(--color-surface);
    color: var(--color-text);
}

.busqueda-manual button,
.btn-add {
    padding: 12px 18px;
    border: 0;
    border-radius: 5px;
    background: var(--color-primary);
    color: white;
    font-weight: bold;
    cursor: pointer;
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

#result {
    padding: 15px;
    margin-bottom: 20px;
    border-radius: 8px;
    text-align: center;
    font-weight: bold;
    color: #903131;
    background-color: var(--color-surface-muted);
}

.data-container {
    margin-top: 30px;
    padding: 20px;
    background: var(--color-surface-muted);
    color: var(--color-text);
    border-radius: 8px;
    box-shadow: 0 2px 8px rgba(35, 51, 43, 0.06);
}

.no-encontrado {
    color: var(--color-error-text);
}

.button-group {
    display: flex;
    gap: 10px;
    margin-top: 15px;
}

.button-group button {
    flex: 1;
    padding: 10px;
    border: none;
    border-radius: 5px;
    cursor: pointer;
    font-weight: bold;
    transition: opacity 0.3s;
}

.button-group button:hover {
    opacity: 0.8;
}

/* Estilos del Modal */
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

.modal-content button {
    padding: 12px;
    background-color: var(--color-primary);
    color: white;
    border: 1px solid transparent;
    border-radius: 5px;
    cursor: pointer;
    font-weight: bold;
    font-size: 16px;
    transition: background-color 0.3s;
}

.modal-content button:hover {
    background-color: var(--color-primary-hover);
}

.modal-content button:disabled {
    opacity: 0.65;
    cursor: wait;
}

.tag-picker,
.selected-tags {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
}

.tag-picker {
    max-height: 100px;
    overflow-y: auto;
}

.tag-picker button,
.selected-tags button {
    padding: 6px 12px;
    border: 0;
    border-radius: 16px;
    background: var(--color-tag-bg);
    color: var(--color-tag-text);
    cursor: pointer;
}

.tag-picker button:disabled {
    opacity: 0.55;
    cursor: default;
}

@media (max-width: 600px) {
    .container {
        padding: 10px;
    }

    .modal-content {
        width: 95%;
        margin: 20% auto;
    }

    .busqueda-manual > div {
        flex-direction: column;
    }
}
</style>
# 🚀 Ejecutar el Proyecto en Local

Sigue estos pasos para descargar, instalar y ejecutar el proyecto **Curso de Rust** en tu computadora.

## 📋 Requisitos previos

Antes de comenzar, asegúrate de tener instalado:

- [Git](https://git-scm.com/)
- [Bun](https://bun.sh/) (gestor de paquetes y runtime)
- [Node.js](https://nodejs.org/) (si alguna dependencia lo requiere)

## 1. Clonar el repositorio

Abre una terminal y ejecuta:

```bash
git clone https://github.com/kevinzl13/curso-rust.git
```

## 2. Entrar al directorio del proyecto

```bash
cd curso-rust
```

## 3. Instalar las dependencias

Ejecuta el siguiente comando para instalar todas las dependencias del proyecto:

```bash
bun install
```

## 4. Ejecutar el servidor de desarrollo

Inicia el servidor local de Astro:

```bash
bun run dev
```

## 5. Abrir el proyecto en el navegador

Una vez iniciado el servidor, abre la siguiente dirección:

**http://localhost:4321/curso-rust/**

¡Listo! Ya puedes explorar el curso de Rust desde tu entorno local.

## 🧞 Comandos disponibles

Todos los comandos deben ejecutarse desde la raíz del proyecto.

| Comando             | Acción                                        |
| ------------------- | --------------------------------------------- |
| `bun install`       | Instala las dependencias del proyecto.        |
| `bun run dev`       | Inicia el servidor de desarrollo local.       |
| `bun run build`     | Genera la versión de producción en `./dist/`. |
| `bun run preview`   | Previsualiza localmente la versión compilada. |
| `bun run astro ...` | Ejecuta comandos de la CLI de Astro.          |

## 📦 Generar la versión de producción

Para comprobar que el proyecto está listo para publicarse, ejecuta:

```bash
bun run build
```

Esto generará los archivos optimizados dentro de la carpeta `dist/`.

Para visualizar esa versión localmente:

```bash
bun run preview
```

## 🛠️ Tecnologías utilizadas

- [Astro](https://astro.build/) — Framework para construir el sitio web.
- [Bun](https://bun.sh/) — Entorno de ejecución y gestor de paquetes.
- [Markdown](https://www.markdownguide.org/) — Formato utilizado para el contenido del curso.
- [GitHub Pages](https://pages.github.com/) — Plataforma de publicación.

## 🌐 Proyecto publicado

Puedes acceder a la versión en producción desde:

[https://kevinzl13.github.io/curso-rust/](https://kevinzl13.github.io/curso-rust/)

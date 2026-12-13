<p align="center">
  <img src="assets/dex-logo-dark.svg" alt="Logo de dexin" width="160">
</p>
 
<p align="center">
  Buscador de archivos <b>100% local</b> y open source, escrito en Rust.
</p>
 
---
 
## Sobre el proyecto
 
**dexin** (comando `dex`) indexa tus carpetas y te permite buscar dentro de tus archivos desde la terminal. Todo se ejecuta en tu equipo: sin cuentas, sin servidores y sin enviar datos a la nube.
 
El objetivo es encontrar el **archivo exacto** que buscas, incluso cuando tienes muchos documentos parecidos, como contratos de distintos clientes.
 
## Tecnología
 
- **[Rust](https://www.rust-lang.org)**: lenguaje del proyecto.
- **[tantivy](https://github.com/quickwit-oss/tantivy)**: motor de búsqueda de texto para indexar y encontrar candidatos.
- **[d3](https://ollama.com/library/d3)** (con [Ollama](https://ollama.com)): modelo de decisión, opcional, que elige el archivo exacto entre los candidatos de tantivy.
- **[clap](https://github.com/clap-rs/clap)**: interfaz de línea de comandos.
 
## Licencia
 
MIT o Apache-2.0, a tu elección.

# Comprobar la documentación

Comprueba que no haya enlaces rotos dentro de `deteccion/` y dibuja todos los diagramas con una versión fijada de Mermaid. **No llega a la app.**

```powershell
npm ci
```

```powershell
$env:NAVEGADOR = "C:\Program Files\Google\Chrome\Application\chrome.exe"; node comprobar.mjs
```

`npm ci` no ejecuta guiones de instalación ni descarga un navegador: usa el que ya haya. Con `--sin-dibujar` solo mira los enlaces y los textos alternativos.

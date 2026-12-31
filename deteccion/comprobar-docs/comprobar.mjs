// Comprueba los enlaces y los diagramas de la documentación y los dibuja con Mermaid.
// Uso: node comprobar.mjs [--sin-dibujar]
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const raiz = resolve(aqui, '..');
const MAXIMO_NODOS = 15;
const fallos = [];

const archivos = readdirSync(raiz, { recursive: true })
  .filter((ruta) => ruta.endsWith('.md') && !/node_modules|comprobar-docs[\\/]salida|[\\/]target[\\/]|[\\/]build[\\/]/.test(ruta))
  .map((ruta) => join(raiz, ruta));

const sinCodigo = (texto) => texto.replace(/^```[\s\S]*?^```/gm, '').replace(/`[^`\n]*`/g, '');

/** Los identificadores que GitHub da a los títulos. */
function anclas(texto) {
  const vistas = new Map();
  const resultado = new Set();
  for (const [, titulo] of texto.replace(/^```[\s\S]*?^```/gm, '').matchAll(/^#{1,6} +(.+?)\s*$/gm)) {
    const base = titulo.replace(/\[([^\]]*)\]\([^)]*\)/g, '$1').toLowerCase()
      .replace(/[^\p{L}\p{N}\p{M}_\- ]/gu, '').replace(/ /g, '-');
    const veces = vistas.get(base) ?? 0;
    vistas.set(base, veces + 1);
    resultado.add(veces ? `${base}-${veces}` : base);
  }
  return resultado;
}

const diagramas = [];
for (const archivo of archivos) {
  const texto = readFileSync(archivo, 'utf8').replaceAll('\r\n', '\n');
  const nombre = relative(raiz, archivo).replaceAll('\\', '/');
  for (const [, destino] of sinCodigo(texto).matchAll(/\]\(([^)\s]+)\)/g)) {
    if (/^(https?|mailto):/.test(destino)) continue;
    const [ruta, ancla] = destino.split('#');
    const objetivo = ruta ? resolve(dirname(archivo), decodeURIComponent(ruta)) : archivo;
    if (!existsSync(objetivo)) fallos.push(`${nombre}: no existe ${destino}`);
    else if (ancla && statSync(objetivo).isFile() && objetivo.endsWith('.md')
      && !anclas(readFileSync(objetivo, 'utf8').replaceAll('\r\n', '\n')).has(decodeURIComponent(ancla))) {
      fallos.push(`${nombre}: no existe el título ${destino}`);
    }
  }
  let numero = 0;
  for (const [, cuerpo] of texto.matchAll(/^```mermaid\n([\s\S]*?)^```/gm)) {
    const id = `${nombre}, diagrama ${++numero}`;
    if (!/accTitle:/.test(cuerpo) || !/accDescr:/.test(cuerpo)) fallos.push(`${id}: falta accTitle o accDescr`);
    diagramas.push({ id, cuerpo });
  }
}

if (!process.argv.includes('--sin-dibujar')) {
  // Un solo documento, para abrir el navegador una vez.
  const salida = join(aqui, 'salida');
  rmSync(salida, { recursive: true, force: true });
  mkdirSync(salida);
  const entrada = join(salida, 'todos.md');
  writeFileSync(entrada, diagramas.map(({ cuerpo }) => `\`\`\`mermaid\n${cuerpo}\`\`\`\n`).join('\n'));
  const ajustes = join(salida, 'navegador.json');
  writeFileSync(ajustes, JSON.stringify({ executablePath: process.env.NAVEGADOR, args: ['--no-sandbox'] }));
  const orden = join(aqui, 'node_modules/@mermaid-js/mermaid-cli/src/cli.js');
  const dibujo = spawnSync(process.execPath, [orden, '-i', entrada, '-o', join(salida, 'dibujado.md'), '-p', ajustes],
    { encoding: 'utf8' });
  if (dibujo.status !== 0) fallos.push(`Mermaid falló: ${dibujo.stderr.slice(0, 2000)}`);
  diagramas.forEach(({ id }, indice) => {
    const svg = join(salida, `dibujado-${indice + 1}.svg`);
    if (!existsSync(svg)) { fallos.push(`${id}: no se pudo dibujar`); return; }
    const dibujado = readFileSync(svg, 'utf8');
    if (/aria-roledescription="error"/.test(dibujado)) fallos.push(`${id}: tiene un error`);
    const nodos = new Set([...dibujado.matchAll(/class="node [^"]*"[^>]*id="([^"]+)"/g)].map((nodo) => nodo[1])).size;
    if (nodos > MAXIMO_NODOS) fallos.push(`${id}: ${nodos} nodos, y el máximo es ${MAXIMO_NODOS}`);
  });
}

fallos.forEach((fallo) => console.error(fallo));
console.log(`${archivos.length} documentos, ${diagramas.length} diagramas, ${fallos.length} fallos`);
process.exit(fallos.length ? 1 : 0);

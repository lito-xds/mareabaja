// Uso: npm run release 1.0.1   -> sube la versión, crea el tag y lo envía a GitHub (GitHub compila y publica)
import { readFileSync, writeFileSync } from 'node:fs';
import { execSync } from 'node:child_process';
const v = process.argv[2];
if (!/^\d+\.\d+\.\d+$/.test(v || '')) { console.log('Uso: npm run release 1.0.1'); process.exit(1); }
const edit = (f, fn) => writeFileSync(f, fn(readFileSync(f, 'utf8')));
edit('package.json', s => s.replace(/"version": "[^"]+"/, `"version": "${v}"`));
edit('src-tauri/tauri.conf.json', s => s.replace(/"version": "[^"]+"/, `"version": "${v}"`));
edit('src-tauri/Cargo.toml', s => s.replace(/^version = "[^"]+"/m, `version = "${v}"`));
const run = c => { console.log('> ' + c); execSync(c, { stdio: 'inherit' }); };
run('git add -A'); run(`git commit -m "Marea Baja ${v}"`); run(`git tag v${v}`); run('git push'); run(`git push origin v${v}`);
console.log(`Listo: GitHub está compilando la versión ${v}. En unos minutos los jugadores recibirán el aviso de actualización.`);

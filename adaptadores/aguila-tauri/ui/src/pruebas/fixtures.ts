// Lee los fixtures que genera `cargo test -p lima-aguila-nucleo --test fixtures`.
import { readFileSync } from 'node:fs';
import type { Mensaje } from '../ipc/tipos';

const carpeta = new URL('../../../../aguila-nucleo/fixtures/', import.meta.url);

export const leerFixture = (nombre: string): Mensaje[] =>
  JSON.parse(readFileSync(new URL(nombre, carpeta), 'utf8')) as Mensaje[];

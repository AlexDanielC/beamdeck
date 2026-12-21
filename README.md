# BeamDeck

Aplicație Windows pentru show de lumini DMX live la evenimente. Proiect privat, în lucru.

[Planul și deciziile](PLAN.md) · [Istoricul versiunilor](CHANGELOG.md)

## Pentru dezvoltare
Necesare: Node, Rust și Microsoft C++ Build Tools.
```
npm install
npm start        # pornește aplicația în lucru
npm test         # testele motorului + verificarea interfeței
npm run exe      # face BeamDeck.exe, închide versiunea deschisă și o pornește pe cea nouă
```
- `motor/` – starea luminilor și calculul semnalului DMX (Rust, testabil fără fereastră)
- `src-tauri/` – fereastra și bucla motorului
- `src/` – interfața și simulatorul (Svelte, Three.js)
- `profiluri/` – tabelele de canale ale aparatelor
- `motor/miscari/clasice.json` – mișcările clasice incluse în program, scrise din proiectul LumiDMX de unealta din `src-tauri/src/lumidmx.rs` (folosită doar la teste); proiectul .x1 nu stă în depozit.

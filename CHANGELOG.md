# Istoricul versiunilor

## 0.2.0 – 19.12.2026
Cutia DMX și testul pe beam-ul real. **Încă neverificat cu o cutie și un beam adevărat.**
- Cutia DMX e găsită și conectată singură; dacă e scoasă din USB, se reconectează. Merg tipurile „simplă” (Open DMX, cip FTDI sau CH340) și „Pro” (Enttec Pro).
- Mesaj clar când cutia e folosită de alt program sau e de un tip necunoscut; „Copiază detaliile cutiei” pentru identificare.
- Pagina „Cutie și test”: fiecare funcție a beam-ului se încearcă pe rând, se notează „Da” sau „Nu, altceva”, iar raportul se copiază dintr-un clic.
- Lămpile se aprind și se sting doar cu apăsare lungă. Resetul nu poate fi trimis din greșeală.
- În simulator: clic pe un beam sau pe lumina lui îl alege; cu Ctrl sau Shift se adaugă la cele alese. Beam-urile alese sunt marcate pe schelă.
- A doua pornire a aplicației aduce în față fereastra deja deschisă.

## 0.1.0 – 19.12.2026
Prima versiune, fără cutie DMX: luminile se văd doar în simulator.
- Un singur `BeamDeck.exe`, fără instalare.
- Motorul DMX: 40 de cadre pe secundă, pe firul lui, separat de fereastră. Mișcarea folosește și canalele fine.
- Simulatorul cu cele 4 beam-uri pe schelă, desenat din semnalul DMX real; se poate ascunde pe laptopurile slabe.
- Alegerea beam-urilor (1–4 sau toate), 15 culori, intensitate, direcție cu mouse-ul sau săgețile.
- Mișcare în cerc, de probă, cu viteză, mărime și diferență între beam-uri reglabile pe loc.
- „Stinge tot” închide complet luminile, nu le lasă la intensitate minimă.
- Temă întunecată (implicită) și deschisă.

Canalele și culorile beam-ului nu sunt încă verificate pe aparatul real.

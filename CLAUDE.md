# CLAUDE.md – BeamDeck

Aplicație Windows (română) pentru control live al luminilor DMX; produs generic, care se va vinde pe licență.
Planul și deciziile: `PLAN.md` (se citește la începutul fiecărei sesiuni).

## Mod de lucru (obligatoriu)
- **Întrebări și plan înainte de cod.** Fiecare etapă se discută și se aprobă de Alex înainte de implementare; vii mereu cu sugestii de îmbunătățire.
- Pași mici; un commit pe pas, mesaj în română. **Push doar la cerere.**
- **Versiuni:** funcție nouă → 0.x.0 / 1.x.0; corecturi → x.y.z; fiecare versiune are intrare în `CHANGELOG.md`.
- **Fără pop-up-uri inutile:** doar cele cu adevărat necesare; restul – mesaje discrete în pagină, opțiuni ținute minte.
- **Fără texte decorative sau termeni tehnici neexplicați** în interfață; un coleg netehnic trebuie să înțeleagă din prima.
- **Fără PowerShell** în scripturi și comenzi (antivirusul le blochează); se folosesc Bash / cmd / Node.
- Numele și identitatea sunt generice, **fără GMN** în aplicație; logo-ul firmei e o opțiune a utilizatorului. GMN Sound apare doar ca client, în configurațiile lui.
- Configurațiile pe clienți stau în `Documente\BeamDeck-configuratii\<Model>\<Model> - <Client>.json`, **niciodată în depozit**; client nou: `npm run configuratie`.
- Depozitul e **public** (hotărât de Alex, 26.12.2026); release-urile cu exe se pun tot aici. Totuși: nicio cheie/parolă în git și **niciun fișier din softul vechi sau din proiectul cumpărat**. Excepție hotărâtă de Alex (21.12.2026, deține drepturile): drumurile mișcărilor din proiectul Toni Cluj, în `motor/miscari/clasice.json`; fișierul .x1 în sine nu intră.
- **Alex nu deschide și nu închide nimic manual:** după fiecare modificare, `npm run exe` construiește, închide BeamDeck-ul deschis și pornește versiunea nouă.

## Specific luminilor
- Aplicația rulează **la evenimente, pe viu**: siguranța în funcționare trece înaintea oricărei funcții noi.
- Nimic nu se consideră gata până nu e testat pe aparatele reale.
- Comenzile pentru lampă și resetul aparatelor nu se trimit niciodată automat.

# CLAUDE.md – GMN Sound Lights (nume provizoriu)

Aplicație desktop (română) pentru controlul luminilor DMX la evenimente, pentru GMN Sound.
Planul și deciziile: `PLAN.md` (se citește la începutul fiecărei sesiuni).

## Mod de lucru (obligatoriu)
- **Întrebări și plan înainte de cod.** Fiecare etapă se discută și se aprobă de Alex înainte de implementare; vii mereu cu sugestii de îmbunătățire.
- Pași mici; un commit pe pas, mesaj în română. **Push doar la cerere.**
- **Versiuni:** funcție nouă → 0.x.0 / 1.x.0; corecturi → x.y.z; fiecare versiune are intrare în `CHANGELOG.md`.
- **Fără pop-up-uri inutile:** doar cele cu adevărat necesare; restul – mesaje discrete în pagină, opțiuni ținute minte.
- **Fără texte decorative sau termeni tehnici neexplicați** în interfață; un coleg netehnic trebuie să înțeleagă din prima.
- **Fără PowerShell** în scripturi și comenzi (antivirusul le blochează); se folosesc Bash / cmd / Node.
- Identitatea vizuală: `Desktop\GMN-Sound-Brand-Kit` (logo, culori, font Jost).
- Depozitul e **public**: nicio dată personală, nicio cheie/parolă și **niciun fișier din softul vechi sau din proiectul cumpărat** în git.

## Specific luminilor
- Aplicația rulează **la evenimente, pe viu**: siguranța în funcționare trece înaintea oricărei funcții noi.
- Nimic nu se consideră gata până nu e testat pe aparatele reale.
- Comenzile pentru lampă și resetul aparatelor nu se trimit niciodată automat.

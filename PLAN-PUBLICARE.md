# Plan strategic de publicare: 196 de aplicații, fără respingeri în masă

PECETE nu trimite totul deodată. Programul de mai jos este implementat în `rollout.mjs`, pasul 8 din interfață și comanda `pecete rollout`.

## Principii

1. **Plafoanele sunt ale PECETE, nu ale magazinelor.** Magazinele nu publică o limită clară. Am ales valori prudente, pe care le poți schimba.
2. **Un cont de dezvoltator atrage toată vina.** Un avertisment sau o suspendare la Google Play poate afecta toate aplicațiile contului și conturile asociate. De aceea se oprește totul la primul avertisment.
3. **Nu crea conturi suplimentare ca să împarți riscul.** Conturile „legate" sunt tratate împreună de Google, iar Apple și Microsoft interzic evitarea regulilor prin conturi multiple.
4. **Valoarea reală bate numărul.** Apple respinge aplicațiile care sunt „site reambalat" (4.2) și pe cele cu cod sau resurse asemănătoare (4.3a). Google Play are reguli pentru webview și funcționalitate minimă. Microsoft cere funcție și valoare distincte (10.1).

## Cele patru niveluri

| Nivel | Ce intră | Unde | Risc |
|---|---|---|---|
| A | Aplicații Rust, extensii, Android reale | winget, Microsoft Store, Snap, Flathub, Chrome/Firefox/Edge, F-Droid, IzzyOnDroid, Play, Galaxy, Huawei, AltStore | mic, dacă trec auditul |
| B | Cele 150 de aplicații HTML | doar itch.io și site-ul tău | foarte mic |
| C | Aplicații HTML cu funcții native confirmate (bifate la pasul 8) | Microsoft Store, Play, App Store | mediu |
| D | Colecția | **o singură aplicație** „Colecția chiuta.ro", cu cele 150 de aplicații înăuntru | mic, pe magazinele mari |

Recomandarea: pune cele 150 de aplicații HTML într-o aplicație-colecție (nivel D) pe Microsoft Store, Play și App Store, nu 150 de listări separate. 150 de listări cu același schelet sunt exact ce descriu regulile de „spam". Colecția e un singur produs, cu conținut bogat, și poți adăuga aplicații noi prin actualizări.

## Ordinea: întâi cele mai probabil de acceptat

`score.mjs` dă fiecărei aplicații un scor de 0–100 **pe fiecare magazin** și cele mai mari scoruri intră primele în val. Scorul este o estimare euristică făcută de PECETE, nu o probabilitate măsurată. Se calculează din:

- **tipul aplicației și magazinul** (de exemplu Rust pe winget pornește de la 85, HTML pe App Store de la 12);
- **auditul**: −30 pentru fiecare problemă blocantă (și scorul nu trece de 40), −6 pentru avertisment, −1 pentru sugestie; fără audit rulat, −8;
- **funcții native** confirmate la o aplicație HTML: +30;
- **asemănarea** cu alte aplicații de același fel: din a 4-a aplicație de același tip, −2 pentru fiecare în plus.

Clasamentul se vede cu `node pecete.mjs rank DIR... [--store ID]` sau prin `/api/rank` în interfață, iar planul îl folosește singur.

## Valurile

- **Val 1 (canar):** 3 aplicații pe magazin, alese dintre cele cu auditul curat și cele mai diferite între ele.
- **Pauză de observare** după fiecare val: 1 zi la itch.io și AltStore, 3–4 zile la Microsoft Store, winget și extensii, 7–8 zile la Play, App Store și Flathub, 14 zile la Galaxy Store (review lent).
- **Val următor:** de 2 ori mai mare, până la maximum 24. Dacă un val are respingeri, următorul nu pornește.
- Se trimite doar **luni–joi**. Vinerea și în weekend nu pleacă nimic, ca să nu rămână o problemă de cont fără nimeni care să o vadă.
- Max. **6 trimiteri pe zi** în total, 1 pe zi la Play, App Store, Galaxy, Huawei, F-Droid, Flathub.
- Max. **3 aplicații de același fel pe săptămână** la același magazin.
- Nu se depășește numărul de aplicații aflate în review (de exemplu 2 la App Store, 4 la Play).

## Întrerupătoare (fail-safe)

| Eveniment | Ce face PECETE |
|---|---|
| 2 respingeri în 14 zile și cel puțin 25% din deciziile ultimelor 30 de zile | pune **magazinul** în pauză 7 zile |
| 6 respingeri în 30 de zile, pe toate magazinele | **oprește tot** |
| Marchezi „Avertisment cont" | **oprește tot** până reiei tu |
| 3 erori la pornirea workflow-ului la același magazin | pune magazinul în pauză |
| Fișierul `~/.pecete/HALT` există, sau butonul „Oprește tot" | **oprește tot** imediat |
| Calculatorul e oprit | nu se trimite nimic (nu există nimic care să ruleze singur) |

Ce nu face: nu citește singur rezultatul review-ului. Tu marchezi „publicat", „respins" sau „avertisment" în pasul 8, pentru că PECETE nu are acces la conturile magazinelor.

## Înainte de fiecare val

1. Auditul fără probleme blocante (pasul 5). Repară din `.prompt.md`.
2. Descriere, capturi de ecran și text de prezentare **diferite** pentru fiecare aplicație. Nu copia aceeași descriere cu alt nume.
3. Politică de confidențialitate reală la o adresă publică.
4. Fiecare aplicație trebuie să facă ceva ce nu face un site simplu: lucru offline, fișiere locale, notificări, integrare cu sistemul.
5. Un singur element comun între aplicații e normal (numele autorului), dar nu aceeași interfață cu alt conținut.

## Dacă primești o respingere

1. Oprește valul curent (PECETE o face singur după a doua).
2. Citește motivul. Un 4.3(a) „spam" nu spune ce anume e asemănător, dar de obicei e codul sau resursele comune cu alte aplicații.
3. Nu retrimite aceeași aplicație neschimbată. Schimbă conținutul sau combin-o în colecție.
4. Dacă același motiv apare la 2 aplicații, oprește toate aplicațiile de același fel.
5. Dacă e suspendare de cont: Google dă **180 de zile** pentru contestare, de la data deciziei. Nu o lăsa să treacă.

## Calendar orientativ (pentru 196 de aplicații)

Cu setările implicite, simularea cu 150 HTML, 20 Rust, 18 Android, 5 extensii și 3 iOS dă 351 de trimiteri programate (unele aplicații merg pe mai multe magazine), între 14 decembrie 2026 și 22 noiembrie 2027, dacă totul e permis. Lanțul cel mai lung e itch.io (150 de aplicații HTML în valuri mici). Android pe Play: 18 aplicații în aproximativ 7 săptămâni. Planul se recalculează dacă apar pauze.

## Comenzi

```
node pecete.mjs rollout status            # progres și sănătate
node pecete.mjs rollout tick              # ce s-ar trimite azi (nu trimite nimic)
node pecete.mjs rollout tick --execute    # pornește workflow-urile permise azi
node pecete.mjs rollout halt --reason "…" # oprește tot
node pecete.mjs rollout resume            # reia
```

Poți rula `tick --execute` o dată pe zi dintr-un `cron` local; face singur verificările de mai sus.

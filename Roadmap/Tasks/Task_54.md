# Task_54 – Abschlussprüfung an echten Discs (durch den Nutzer, am Ende)

## Ziel

Einmalige Prüfung der gesamten App an echten Discs, **wenn alle Tasks
(42–53) erledigt sind** – durch den Nutzer am eigenen Laufwerk. Ergebnis ist
die ausgefüllte Matrix in `docs/bluray-verification.md`; jeder Fehlschlag wird
zu einem eigenen Fehler-Task (Nummer ab 55) statt in diesem Task verbastelt.
Keine Codeänderung in diesem Task.

## Hintergrund (Stand 12/2026)

- Die Matrix in `docs/bluray-verification.md` ist leer (bis auf den
  BDAV/AVCHD-Nachtrag); alle Aussagen der Tasks 42–53 stammen aus Fixtures.
- Dieser Task ist die einzige Stelle, an der „funktioniert an echten Discs“
  belegt wird; er steht bewusst am Ende, damit einmal alles geprüft wird.

## Abhängigkeiten

- Tasks 42–53 erledigt.

## Vorgehen (Checkliste für den Nutzer)

Je Disc/Disk eine Zeile in der Matrix; geprüft wird:

1. **Analyse**: Disc-Art, Titelzahl plausibel, Warnungen gelesen
   (BD+-Generation, MKBv82, 3D, Laufwerksprofil).
2. **DVD**: CSS-Disc normal; ARccOS-/verkratzte Disc im Rettungsmodus mit
   Bildkontrolle der ersten zwei Minuten.
3. **Blu-ray AACS/BD+/ScreenPass**: freier Weg mit KEYDB; ohne Key klare
   Meldung; BD+ Gen ≥ 4 Warnung erscheint; MKBv82-Hinweis nur bei Bedarf.
4. **3D**: Chip „3D“ + Warnung „nur Basis-View“; Export = 2D-Basis-View ohne
   Doppelbilder; mit MakeMKV-Backend 3D-Track vorhanden (Gegenprobe).
5. **UHD**: Gate-Meldung mit/ohne LibreDrive, Unit Keys, BEE; mit
   LibreDrive/MakeMKV Hauptfilm; Laufwerksprofil/-status in Diagnose gegen
   `sg_inq`/`makemkvcon f --info` abgleichen.
6. **BDAV/AVCHD**: unverschlüsselte BD-RE (Clipfolge in Reihenfolge, Warnung
   gelesen), AACS-BDAV (klare Abweisung, ggf. MakeMKV-Weg), AVCHD-DVD (normal
   oder Kurzclip-Warnung).
7. **DVD-VR**: Meldung erscheint, kein Fehlversuch.
8. **MakeMKV-Backup** (Task_48): Zielordner mit BDMV/CERTIFICATE, im Player
   ohne Key nutzbar; Abbruch räumt auf; zu wenig Platz → Zahl vor Start.
9. **ISO-Export** (Task_52): ISO mounten, BDMV/CERTIFICATE vollständig,
   Hauptfilm abspielbar; Abbruch ohne Reste.
10. **Nachkontrolle** (Task_53): „geprüft“ im Job, `verified` im Manifest;
    Schalter aus = schneller.
11. **Laufwerk**: Diagnose zeigt Modell/Firmware/AACS-Feature wie
    `sg_inq`/libaacs-Log; LibreDrive-Zustand (Enabled/Possible/Unbekannt) wird
    nicht schöngeredet.

## Umsetzung (Agent)

1. Matrix-Vorlage und Checkliste in `docs/bluray-verification.md` aktualisieren,
   wenn Tasks fehlen.
2. Nach der Rückmeldung des Nutzers: Zeilen eintragen; pro Fehlschlag einen
   `Task_55+`-Datei mit Repro, Erwartung, Meldung/Log anlegen (kein Code!
   nicht selbst fixen, erst nach Nutzer-Freigabe).

## Tests

- keine (manuelle Prüfung).

## Manuelles Prüfprotokoll

- siehe Vorgehen.

## Risiken und Alternativen

- Ohne echte Discs bleibt alles „Fixture-belegt“; dieser Task ist der einzige
  Weg, das ehrlich zu ändern. Zeitbedarf: 1 Abend mit passenden Discs.

## Quellen

- `docs/bluray-verification.md`, Tasks 42–53 (deren Abschnitte „Manuelles
  Prüfprotokoll“), `AUDIT-kopierschutz.md`

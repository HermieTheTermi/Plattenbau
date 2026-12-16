# Task_53 – Export-Nachkontrolle: fertige Dateien automatisch prüfen

## Ziel

Nach jedem abgeschlossenen Export prüft Plattenbau die erzeugte Datei selbst:
vollständig dekodierbar, Dauer passt zur Analyse, im Manifest als geprüft
vermerkt. Schlägt die Prüfung fehl, bleibt die Datei liegen, der Job gilt nicht
still als „erledigt“, sondern zeigt das erste Problem auf Deutsch. Das ist
keine Bildinhalts-QA (kein Blocken/Szenen), nur Lese- und Dauerprüfung.

## Hintergrund (Stand 12/2026)

- Manifest-Einträge (`core/src/archive.rs::ManifestEntry`) tragen Größe, blake3,
  Art usw.; `verify_archive` prüft Existenz/Größe/blake3. Ein Feld für die
  Dekodierprüfung fehlt.
- `ffmpeg -v error -xerror -i <datei> -map 0 -f null -` dekodiert alle Streams
  und bricht mit Exit ≠ 0 beim ersten Fehler; ohne `-xerror` kann der Exit 0
  sein und Fehler stehen nur auf stderr – beides auswerten.
- Volle Prüfung großer Remuxe dauert mehrere Minuten (50-GiB-Datei = ganze Datei
  dekodieren); daher: Einstellung `verify_exports` (Default true), Meldung im
  Job („Prüfung …“), schnell abschaltbar.
- Titel aus dem Rettungsmodus können absichtlich Lücken haben: dort nur
  Warnung, kein Fehler.

## Abhängigkeiten

- Task_48 (Backup-Jobs), Task_52 (ISO-Export) – die Prüfung gilt für alle
  Exporte (MKV/MP4, gerettete Titel, ISO).

## Umsetzung (TDD)

1. `core/src/verify.rs` (neu):
   - `pub struct ExportCheck { pub ok: bool, pub problems: Vec<String> }` und
     `pub fn check_export(runner: &dyn ProcessRunner, ffprobe: &Path, ffmpeg: &Path, file: &Path, expected_duration: Option<f64>, rescue: bool, cancel: &CancelToken, on_progress: &mut dyn FnMut(u64, u64)) -> ExportCheck` (Namen/Form an die vorhandenen Export-Muster anpassen).
   - Schritt 1: ffprobe – Dauer und Streams; leer/keine Streams → Problem. Schritt 2: ffmpeg-Dekodierlauf `-v error -xerror -i <datei> -map 0 -f null -`; stderr sammeln (gekürzt, max. 10 Zeilen); Exit ≠ 0 oder Fehlerzeilen → Problem. Dauerabweichung > 2 s → Problem. `rescue == true`: Probleme nur als Warnung (ok bleibt true, Text „nur Warnung“).
   - Fehler in der Analyse-Phase (Probe-Problem) sind kein Export-Problem.
2. Queue: nach erfolgreichem Export und nach ISO-Export `check_export` aufrufen, wenn `settings.verify_exports`; Ergebnis ins Manifest (`verified: Option<bool>`, `verified_at` / `verify_note`, serde default für alte Manifeste) und ins Job-Protokoll; bei `ok == false` Job-Zustand „Fertig, Prüfung fehlgeschlagen“ mit erstem Problem (bestehendes Statusmodell prüfen, englische Kennung/State nicht neu erfinden).
3. Einstellungen: `verify_exports: bool` (Default true) in `settings.rs` + `SettingsPage.svelte`-Schalter + `types.ts`.
4. Tests: `tests/verify.rs` (neu) mit Fake-Runner: guter Lauf (Exit 0, leere stderr) → ok; `-xerror`-Exit ≠ 0 → Problem mit Meldung; Exit 0 mit Fehlerzeile auf stderr → Problem; Dauerabweichung 5 s → Problem, 1 s → ok; `rescue` → nur Warnung; Abbruch → kein Hänger. `tests/queue.rs`: Job mit Prüfung setzt Manifest `verified: true`; Fehlerfall → Status + Meldung, Datei bleibt. `tests/archive.rs`: altes Manifest ohne Feld lädt weiter. UI-Test für den Einstellungs-Schalter.

## Tests

- siehe Umsetzung (zählt als Testabschnitt).

## Manuelles Prüfprotokoll

1. Normaler Export → Job endet mit „geprüft“, Manifest enthält `verified: true`.
2. Absichtlich beschädigte MKV (Datei kürzen) in den Archivordner legen, `verify_archive` → Problem.
3. Schalter aus: keine Prüfung, Job schneller fertig.
4. Rettungsmodus-Titel: nur Warnung, Job bleibt grün.

## Risiken und Alternativen

- Volle Dekodierung kostet Zeit; Alternative nur `-c copy`-Remux-Prüfung wäre schneller, erkennt aber kaputte NALs/Bitstream-Fehler nicht – volle Dekodierung als Standard, Schalter zum Abschalten.
- Kein Bildvergleich, keine Inhalts-QA (bewusst).

## Quellen

- FFmpeg-Doku `-xerror`, `null`-Muxer: https://ffmpeg.org/ffmpeg.html
- Eigene Muster: `core/src/export.rs`, `core/src/encode.rs`, `core/src/archive.rs`

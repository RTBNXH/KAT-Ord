# KATRUNES, Katordinals, Katoshi — terminology and asset-selector specification

**Decision date:** 2026-12-29
**Decided by:** Ivan (DeWayn Blaze, RTBNXH)
**Status:** display/specification only. KAT testnet is live; testnet KAT has no
value. KAT mainnet is NOT live and remains NO-GO until independent review.

## 1. Terminology (user-facing KAT labels)

| Display term | Meaning | Technical sublabel kept where useful |
| --- | --- | --- |
| **KATRUNES** | KAT's fungible-asset system (plural / section heading) | Runes protocol |
| **KatRune** | One KAT fungible asset (singular) | rune |
| **KatRune Markets** | Market/listing surfaces for KatRunes | — |
| **Forge a KatRune** | Create a new KatRune | etch / mint |
| **Katordinals** | KAT inscriptions / ordinal-style assets | inscriptions |
| **Katoshi** | Smallest KAT unit: 1 KAT = 100,000,000 Katoshi | sat (internal/API only) |
| **Katoshi/vB** | KAT fee-rate display | sat/vB (internal/API only) |

- Headings, tabs, buttons, and empty states in wallet, portal, Pi, TV,
  extension, portable, and docs surfaces use the display terms above.
- Etch/mint remain as technical sublabels (e.g. "Forge a KatRune (etch)"),
  because those are the protocol operation names.
- Bitcoin's own assets stay **Bitcoin Runes / Ordinals** — they are not ours
  to rename. Only KAT-chain assets take the Kat- prefix.
- Existing on-chain KatRune names and IDs (e.g. `FORGE•KAT•NAME`) are
  immutable history and are never renamed.

## 2. Katoshi

- 1 KAT = 100,000,000 Katoshi; 0.00000001 KAT = 1 Katoshi. Same on testnet
  and mainnet. See `KATOSHI.md` where present in this repository family.
- Display name only, not a consensus change: amount arithmetic, supply,
  block reward (12.375 KAT/block), halving, fee rules, transaction format,
  and validation are unchanged. No fork is required or implied.
- Bitcoin-denominated views keep **sat / sat/vB**; Katoshi labels apply only
  to KAT amounts and KAT fee rates.

## 3. Asset selector specification

Every wallet/portal/TV surface that can hold, send, list, or forge assets
presents one explicit asset selector before any action. The selected asset
type scopes balances, coin selection, fees, and confirmation screens; asset
types are never silently mixed in one action.

| Selector entry | Covers | Notes |
| --- | --- | --- |
| **KAT** | Native coin balance, send/receive | Amounts shown in KAT and Katoshi |
| **KatRunes** | Fungible KatRune balances | Per-KatRune balance, forge (etch/mint), transfer, markets |
| **Katordinals** | Inscriptions | Each inscription individually selectable; never treated as plain KAT |
| **KATLAS** | KATLAS plots/world assets | Plot identity shown before any transfer |
| **Characters** | Character assets | Named character identity shown before any transfer |
| **Domains** | `.kat`, `.kom`, `.rom`, `.8ie` names | Full name incl. suffix shown; resolver/live status labelled per suffix, never assumed |

Selector rules:

1. The selector shows, per entry, the spendable balance or item count, and
   separately any protected/locked amount — never a single merged number
   that hides protected assets.
2. Switching the selector re-scopes the whole screen (balance, history,
   actions). An action started under one asset type cannot complete under
   another.
3. Empty states name the asset type ("No KatRunes yet", "No Katordinals
   yet"), not a generic "No assets".
4. Domain entries always render the full suffix (`.kat` / `.kom` / `.rom` /
   `.8ie`); a name without its suffix is not a complete identifier.

## 4. Protected UTXOs

- UTXOs carrying Katordinals, KatRunes, KATLAS plots, characters, or domains
  are **protected**: ordinary KAT sends, fee bumps, and change handling must
  never select them as plain KAT inputs, and they must never be consumed as
  change.
- A protected UTXO moves only through an explicit asset-transfer action
  started from its selector entry, with the asset identity shown on the
  confirmation screen.
- If spendable KAT is insufficient without touching protected UTXOs, the
  action fails closed with that reason shown — it does not fall back to
  protected inputs.

## 5. PSBT safety

- Every signing request shows, before approval: asset type and identity,
  each input (and whether it is protected), each output and recipient,
  change destination, and total fee in Katoshi and Katoshi/vB.
- No blind signing: a PSBT whose asset movement cannot be decoded and
  displayed is rejected, not signed.
- Reject any PSBT that spends a protected UTXO outside an explicit
  asset-transfer action, pays change to an address outside the wallet
  without that being shown, or whose sighash/fee figures do not reconcile
  with the displayed totals.
- Seller signatures in market flows stay hidden until purchase terms are
  final (sniping protection); a listing PSBT is never broadcastable by a
  third party before settlement.

## 6. TV is watch-only

- TV surfaces are **watch-only**: no seed phrase, private key, or signing on
  the TV, ever. Pairing is by QR code from the phone/wallet.
- The TV may display balances, KatRunes, Katordinals, KATLAS, characters,
  and domains, and may prepare an unsigned request, but approval and
  signing happen on the phone/wallet only.
- Any TV flow that asks for a seed or password to sign is a defect; stop
  and report it rather than completing it.

## 7. Protocol and API compatibility (exact, unchanged)

This rename is display-only. Nothing consensus, protocol, or API breaks:

- Runestone encoding, OP_RETURN magic/protocol bytes, and etch/mint
  operation semantics are unchanged.
- API routes: **`/runes` stays canonical.** A `/katrunes` alias (same
  handler) is specified for gateway1 + RAK gateways but is **pending
  gateway deploy** — audited 2026-12-29, `/runes` returned 200 and
  `/katrunes` returned 404 on gateway1/gateway2. Do not document or claim
  `/katrunes` as live until a gateway deploy is verified.
- JSON field names are unchanged: `runes`, `runeCount`, `runeId`, `name`,
  `supply`. Internal variable/function names may keep `rune`/`sat`.
- Clients must keep calling `/runes` and reading the existing field names;
  the alias, once deployed, is additive only.

Function over hype. Evidence over promises. Build functional technology that lasts.

## Repository note (KAT-Ord)

This is the `ord` fork for KAT. Upstream `ord` documentation, code
identifiers, and Bitcoin Ordinals/Runes references keep their upstream
terminology. KAT-facing surfaces label KAT inscriptions **Katordinals**
and KAT fungible assets **KATRUNES / KatRune** per this specification;
protocol encoding and API field names are unchanged (see §7).

## 8. Paper trail / milestone ledger entry

- **2026-12-29 — Ivan go-ahead (repeated):** process the cloned repos and
  land this terminology/specification as documentation PRs. No new repo.
- Fee-rate display is **Katoshi/vB** — spelling **K-A-T-O-S-H-I** — never
  "KAT/vB". KAT amounts: Katoshi. Bitcoin amounts/fees keep **sat / sat/vB**.
- Branch: `katrunes-display-2026-12-29` in each of Killah-Audio-Tools
  (design), Killah-Audio-Tools-Whitepaper, and KAT-Ord. The PR creation and
  merge timestamps on GitHub are the timestamped receipt for this entry;
  this section is the in-repo milestone ledger record.
- Receipt documents: this file (`KATRUNES.md`) plus `KATOSHI.md` where
  present in the repository family.

## 9. Rare KATs

- **Rare KATs** is the display name (formerly "Rare Satoshis" in KAT
  surfaces). The display unit is **Katoshi**; fee rates **Katoshi/vB**.
  Bitcoin rare-sat surfaces keep sat terminology.
- Compatibility: existing API routes/aliases containing `rare-sats` are
  kept unchanged, as are JSON field names. The rename is display-only and
  breaks no client.
- Milestone: **2026-12-29 — Rare KATs naming locked** alongside
  KATRUNES/Katordinals/Katoshi (Ivan decision, this paper trail).
- Rare KAT UTXOs are protected UTXOs under §4: never spent as plain KAT
  or change; they move only via an explicit asset-transfer action.

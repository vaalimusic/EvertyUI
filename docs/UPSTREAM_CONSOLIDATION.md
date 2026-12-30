# EvertyUI 0.4.0 — upstream consolidation (draft)

Date: 2026-12-30. Destination: vaalimusic/EvertyUI, base commit `ec0befcac20a23cc9ce0a7946d003a3ee82d523a`. All donor repositories were read-only. Source inventories are default-branch snapshots; no claims about local/unpushed work or every development branch. Blob SHAs returned by GitHub were checked against the initial trees for the retrieved source paths.

## Donor revisions and decisions

| Repository | Default branch commit | Vendored path | Decision |
|---|---|---|---|
| evertydesk-api-server-wordpress-plugin | `1123ed79366cdc3824b841321ee11bd6fdd1c2c7` | `evertydesk-next/desktop-next/everty-ui` | DesignTokens, SurfaceMaterial, gradient, decorative cache, popup menu, workspace chrome, titlebar preference, SVG rasterization, hover redraw and preferred font selection. Excluded native Win32 subclass and deferred font loader. |
| EvertySSH | `7f93e0a0928452ee4de15c2ad0038a52b85529a2` | `crates/everty-ui` | 0.3.1 manifest; older core with fewer password/IME/focus features than destination; preserve newer base. File-browser UI tied to SSH/SFTP data; no raw copy. |
| EvertyMultiLink | `026ca585ebdcfc465c985725ee8dfa7816d36b3e` | `EvertyUI` | Exact opaque-destination span blending optimization and its exhaustive channel test; adapted row-index scrollbar. Preserve destination text editor and stroke paths. |
| PDF_Redaktor_new | `07246e2685b8ec781acce08750e20a76e1e998f7` | `EvertyUI` | StrokePath and row-copy image path already present in base; preserve them, harden malformed path input. Form layout linked to PDF state stays in app. |
| aura | `1b0ee749de0fe4cd9b8c36146f2d22f65562a2db` | `everty-ui` | Older vendored core, application UI depends on aura_core; preserve newer base; no raw copy. |
| VAALI-STUDIO-DAW | `76b87640d45693d9f5e7c560c794e92f2f7e41ae` | `vendor/everty-ui` | Coordinate types, interaction state machine, semantic cursor kinds (native fallback only), numeric parameter gestures, panel translation, color mapping, Unicode and file events, IME state. GPU backend, cursor bitmaps, auxiliary-window runner and raw layout cache deferred. |

## Source-to-destination mapping

- Desk: `src/{decorative_assets,materials,popup_menu,workspace_chrome,theme,renderer,widgets}.rs`, `src/platform/{titlebar,runner,system_font}.rs`. Adaptations: keep `forbid(unsafe_code)`, do not import HWND subclass, opt-in font preference with no new dependencies, preserve old default theme/font constructor, modal popup input isolation; project-specific enum labels remain optional presets, not application dependencies.
- DAW: `src/{geometry,input,window,interaction,cursor,widgets,renderer}.rs`, `src/platform/winit.rs` and selected keyboard/file-event handling from runner. Cursor bitmap loading and GPU excluded; semantic fallback only. Both gradient endpoints participate in map_colors and gradient rects translate in scoped panels. Scoped panel restores prior layer and clip stack. Parameter ranges guarded against nonfinite metadata. Native file events carry paths only, do not open files.
- MultiLink: `EvertyUI/src/renderer.rs` span cache and regression test, `crates/multilink-app/src/scrolling.rs` item scrollbar. No networking or subscription logic imported.
- PDF: destination already contains its stroke path and image fast path; retain rather than downgrade. Added guard for empty/nonfinite stroke paths.
- SSH/aura: no unique generic vendored implementation selected after comparing source hashes and reviewing differences. Existing password redaction, undo, IME, focus, and accessibility primitives retained.
- Independent Gallery written against AppRunner rather than reusing Desk's huge Gallery, which requires product FrameRenderer and generated icons.

## Verification

- Local Rust toolchain unavailable (cargo/rustc missing); no compilation, runtime rendering, benchmarks, or platform smoke tests performed locally. Cargo.toml and Cargo.lock parsed as TOML; lock dependency graph unchanged. Source provenance checked against tree blob SHAs. New integration tests cover nested gradient panel clips, exclusive menu, negative-screen-coordinate fractional DPI, row scrollbar; donor unit tests retained/imported.
- CI workflow attempts `cargo test --locked` and `cargo check --locked --all-targets` on Linux, Windows, macOS. GUI/manual/benchmark checks remain required even if CI passes.
- Draft only; not a release or compatibility claim. New public enum variants can break downstream exhaustive matches; version bumped to 0.4.0. No application manifests changed.

## Deferred / acceptance checklist

- [ ] CI passes on all three platforms; check lock and MSRV.
- [ ] Open Gallery on each platform, test focus/IME, menu dismiss, mouse drag, 100/125/150/200% DPI, narrow windows.
- [ ] Compare existing raster/text/layout/virtual-list benchmarks to baseline on same hardware; verify idle and event-to-present latency.
- [ ] Review Win32 native chrome multi-window state, ownership and unsafe boundary separately. Keep it out of safe core until then.
- [ ] Design optional GPU compositor with equivalent clipping, gradients and software fallback. No mandatory GPU dependency.
- [ ] Review DAW raw layout cache for secret lifetime, byte limits, and font invalidation before importing. No caching of unmasked secrets.
- [ ] Evaluate auxiliary windows, cursor artwork ownership, platform drag positions, extra UI controls (multiline editor, searchable ComboBox, accessibility adapter), and app-specific retained-widget adapters separately.
- [ ] Manual report for missing tree and non-default branches; never change donor repositories.

## All accessible repositories — default tree scan

| Repository | Branch | Tree entries | EvertyUI path match |
|---|---|---:|---|
| kek | master | unavailable | — |
| StartSteps | master | 1 | — |
| ums | main | unavailable | — |
| chiamia.com | main | 1450 | — |
| exchange.chiamia.com | main | 6698 | — |
| fckup.ru | main | 11493 | — |
| night | master | 8 | — |
| PHPMailer | master | 197 | — |
| marketplace_ozon | master | 10 | — |
| geofeed_wordpress | main | 5 | — |
| whmcs-yoomoney-gateway | master | 899 | — |
| TaskFlow-Ai | main | 64 | — |
| tflow2 | main | 290 | — |
| rsurl | main | 204 | — |
| skedo_flutter | main | 243 | — |
| rsurl_backend | main | 3 | — |
| ViewRace | main | 151 | — |
| cat_camera | main | 205 | — |
| tg_to_max | main | 54 | — |
| webgpt_to_api | main | unavailable | — |
| relax_mix | main | 230 | — |
| EvertyIPCAM_1 | main | 64 | — |
| PDF_Redaktor | main | 3219 | — |
| AtletPDF_Site | main | 60 | — |
| PDF_Redaktor_new | main | 703 | yes |
| support_master | main | 265 | — |
| evertydesk-server | master | 145 | — |
| EvertyGame | main | 463 | — |
| SkedoOS | main | 114 | — |
| ECall_Backend | main | 142 | — |
| ECall_android | main | 86 | — |
| evertydesk-api-server-wordpress-plugin | main | 5998 | yes |
| ANYDESK_MAC | main | 39 | — |
| rustdesk | master | 1117 | — |
| everty-workflows | main | 35 | — |
| EvertyDesk_Lite | master | 5026 | — |
| everty-vless | main | 131 | — |
| mix-teacher-ai | main | 15 | — |
| EVRT.percetual_latency | main | 1 | — |
| evrt2ckmax | main | 14 | — |
| Visual-IDE-for-Networks-VI4N- | main | 143 | — |
| mathroots | master | 79 | — |
| EvertyDisplayLite | main | 151 | — |
| Count-Krupa | main | 1796 | — |
| interluderust | main | unavailable | — |
| aura | main | 140 | yes |
| EvertySSH | main | 108 | yes |
| EVERTYRDP | master | 2438 | — |
| EvertyMultiLink | main | 318 | yes |
| EvertyMultiLink-server | main | 30 | — |
| z3r0 | main | 1398 | — |
| EvertyUI | main | 41 | yes |
| UpscalerPC-MAC | main | 63 | — |
| VAALI-STUDIO-DAW | main | 483 | yes |
| EvertyTrade | main | 398 | — |
| everty-infrastructure | main | unavailable | — |

Trees unavailable for empty repositories and interluderust (connector read failed); no assertion about their source. All other listed trees returned without truncation. This inventory detects known path names; it does not prove that no differently named or uncommitted UI code exists.

## Reproduction

The donor blob IDs used during comparison are listed below. No credentials, product data, or unrelated code were imported.

| Repository | Path | Blob SHA |
|---|---|---|
| evertydesk-api-server-wordpress-plugin | `evertydesk-next/desktop-next/everty-ui/Cargo.lock` | `f20cb5d9a3c6452e15c01e0994b3207dd0d136a5` |
| evertydesk-api-server-wordpress-plugin | `evertydesk-next/desktop-next/everty-ui/Cargo.toml` | `230455bb5a2f1942dfb7c46ed79e67237bd6f54e` |
| evertydesk-api-server-wordpress-plugin | `evertydesk-next/desktop-next/everty-ui/src/decorative_assets.rs` | `092eee4f36fb93934cd8f7ad407efd69970110bc` |
| evertydesk-api-server-wordpress-plugin | `evertydesk-next/desktop-next/everty-ui/src/lib.rs` | `48be0841cdd54b536b96f91ab0c1c9e6be24a16f` |
| evertydesk-api-server-wordpress-plugin | `evertydesk-next/desktop-next/everty-ui/src/materials.rs` | `e95302eb6c06db526cbdef022a74c4bf27dce818` |
| evertydesk-api-server-wordpress-plugin | `evertydesk-next/desktop-next/everty-ui/src/platform/mod.rs` | `9104315bd3e7416e7c4ab1a1915a22042ffb05ed` |
| evertydesk-api-server-wordpress-plugin | `evertydesk-next/desktop-next/everty-ui/src/platform/runner.rs` | `416b544bc25cef3252967fcaee7323fda60a628e` |
| evertydesk-api-server-wordpress-plugin | `evertydesk-next/desktop-next/everty-ui/src/platform/system_font.rs` | `534d98b7c24a18ac100a0d87f165671d73822e2e` |
| evertydesk-api-server-wordpress-plugin | `evertydesk-next/desktop-next/everty-ui/src/platform/titlebar.rs` | `47a87783a8943466c6564f89198b01bea23bde96` |
| evertydesk-api-server-wordpress-plugin | `evertydesk-next/desktop-next/everty-ui/src/platform/windows_titlebar.rs` | `cafbd557deadedc301ce40ea0fb96e71fa763c97` |
| evertydesk-api-server-wordpress-plugin | `evertydesk-next/desktop-next/everty-ui/src/popup_menu.rs` | `780c1b544e9339b078fb84616835bca98d68b3f4` |
| evertydesk-api-server-wordpress-plugin | `evertydesk-next/desktop-next/everty-ui/src/renderer.rs` | `70aee8d79165f4aab01b6498904e7dd97c63e86c` |
| evertydesk-api-server-wordpress-plugin | `evertydesk-next/desktop-next/everty-ui/src/text.rs` | `b27559099882a9070f4ffaeeb7c5e732454680b1` |
| evertydesk-api-server-wordpress-plugin | `evertydesk-next/desktop-next/everty-ui/src/theme.rs` | `82eaf6046fe2e173aa2f4734e4b463de6ac8221d` |
| evertydesk-api-server-wordpress-plugin | `evertydesk-next/desktop-next/everty-ui/src/widgets.rs` | `e5bf8437e884d8d3f7eedff0c9beda760f2ed51d` |
| evertydesk-api-server-wordpress-plugin | `evertydesk-next/desktop-next/everty-ui/src/workspace_chrome.rs` | `9b9123a3b4d36e20266f4eca50b28b62f6e15061` |
| EvertySSH | `crates/everty-ui/Cargo.toml` | `75865f6f6d5b3dfb83d873622df961f433e9e440` |
| EvertySSH | `crates/everty-ui/src/input.rs` | `a53937a5c3a966b3f5b430117f342bd0c7bfd881` |
| EvertySSH | `crates/everty-ui/src/lib.rs` | `143a5c8d31b051e9e25d192542a09b01a7ab149d` |
| EvertySSH | `crates/everty-ui/src/platform/mod.rs` | `464c0a89360d558314548faa9fb3ddda98b56693` |
| EvertySSH | `crates/everty-ui/src/renderer.rs` | `ff3a7f56bb19964a1c3a2c51d931c9582fe30fa6` |
| EvertySSH | `crates/everty-ui/src/scroll.rs` | `e222c3af565974e03a4bc2e026b4364da0ffa169` |
| EvertySSH | `crates/everty-ui/src/text.rs` | `d878b15858311218d9b7677ca09ef0b182457e14` |
| EvertySSH | `crates/everty-ui/src/text_field.rs` | `827f2d4b83bfa2045c5e6564f4a8f325a6175d67` |
| EvertySSH | `crates/everty-ui/src/theme.rs` | `9fc742eedec4a6bc853e41dddc0373dadaec47e7` |
| EvertySSH | `crates/everty-ui/src/virtual_list.rs` | `8565f0d1ef6c5983c4f19c00a90d4edf0a2084a5` |
| EvertySSH | `crates/everty-ui/src/widgets.rs` | `b829285eed0b363fa5aca3ec245a90d6c4751c77` |
| EvertySSH | `crates/everty-ui/src/window.rs` | `85db8568d7bd1101d8670c5a72a85ad110bdf630` |
| EvertyMultiLink | `EvertyUI/Cargo.lock` | `34915ebe84230e38cf3e4ff5faab2105107b2f45` |
| EvertyMultiLink | `EvertyUI/Cargo.toml` | `b233973f1234177e0d592d73f8c9242a869fc9b8` |
| EvertyMultiLink | `EvertyUI/src/input.rs` | `a53937a5c3a966b3f5b430117f342bd0c7bfd881` |
| EvertyMultiLink | `EvertyUI/src/lib.rs` | `143a5c8d31b051e9e25d192542a09b01a7ab149d` |
| EvertyMultiLink | `EvertyUI/src/platform/mod.rs` | `464c0a89360d558314548faa9fb3ddda98b56693` |
| EvertyMultiLink | `EvertyUI/src/renderer.rs` | `63c9dd1ff890fcf481d9bf2a0b5b05d528ea1678` |
| EvertyMultiLink | `EvertyUI/src/scroll.rs` | `e222c3af565974e03a4bc2e026b4364da0ffa169` |
| EvertyMultiLink | `EvertyUI/src/text_field.rs` | `c864ed93811f7dc35a803b2f02396d593311fdb0` |
| EvertyMultiLink | `EvertyUI/src/virtual_list.rs` | `8565f0d1ef6c5983c4f19c00a90d4edf0a2084a5` |
| EvertyMultiLink | `EvertyUI/src/widgets.rs` | `b829285eed0b363fa5aca3ec245a90d6c4751c77` |
| EvertyMultiLink | `EvertyUI/src/window.rs` | `85db8568d7bd1101d8670c5a72a85ad110bdf630` |
| PDF_Redaktor_new | `EvertyUI/Cargo.lock` | `34915ebe84230e38cf3e4ff5faab2105107b2f45` |
| PDF_Redaktor_new | `EvertyUI/Cargo.toml` | `b233973f1234177e0d592d73f8c9242a869fc9b8` |
| PDF_Redaktor_new | `EvertyUI/src/input.rs` | `a53937a5c3a966b3f5b430117f342bd0c7bfd881` |
| PDF_Redaktor_new | `EvertyUI/src/lib.rs` | `143a5c8d31b051e9e25d192542a09b01a7ab149d` |
| PDF_Redaktor_new | `EvertyUI/src/platform/mod.rs` | `464c0a89360d558314548faa9fb3ddda98b56693` |
| PDF_Redaktor_new | `EvertyUI/src/renderer.rs` | `7b20908f2217415d075b93040880cc5e9798e9ea` |
| PDF_Redaktor_new | `EvertyUI/src/scroll.rs` | `e222c3af565974e03a4bc2e026b4364da0ffa169` |
| PDF_Redaktor_new | `EvertyUI/src/text_field.rs` | `c864ed93811f7dc35a803b2f02396d593311fdb0` |
| PDF_Redaktor_new | `EvertyUI/src/virtual_list.rs` | `8565f0d1ef6c5983c4f19c00a90d4edf0a2084a5` |
| PDF_Redaktor_new | `EvertyUI/src/widgets.rs` | `b829285eed0b363fa5aca3ec245a90d6c4751c77` |
| PDF_Redaktor_new | `EvertyUI/src/window.rs` | `85db8568d7bd1101d8670c5a72a85ad110bdf630` |
| aura | `everty-ui/Cargo.toml` | `b233973f1234177e0d592d73f8c9242a869fc9b8` |
| aura | `everty-ui/src/input.rs` | `a53937a5c3a966b3f5b430117f342bd0c7bfd881` |
| aura | `everty-ui/src/lib.rs` | `143a5c8d31b051e9e25d192542a09b01a7ab149d` |
| aura | `everty-ui/src/platform/mod.rs` | `464c0a89360d558314548faa9fb3ddda98b56693` |
| aura | `everty-ui/src/renderer.rs` | `ff3a7f56bb19964a1c3a2c51d931c9582fe30fa6` |
| aura | `everty-ui/src/scroll.rs` | `e222c3af565974e03a4bc2e026b4364da0ffa169` |
| aura | `everty-ui/src/text.rs` | `d878b15858311218d9b7677ca09ef0b182457e14` |
| aura | `everty-ui/src/text_field.rs` | `827f2d4b83bfa2045c5e6564f4a8f325a6175d67` |
| aura | `everty-ui/src/theme.rs` | `9fc742eedec4a6bc853e41dddc0373dadaec47e7` |
| aura | `everty-ui/src/virtual_list.rs` | `8565f0d1ef6c5983c4f19c00a90d4edf0a2084a5` |
| aura | `everty-ui/src/widgets.rs` | `b829285eed0b363fa5aca3ec245a90d6c4751c77` |
| aura | `everty-ui/src/window.rs` | `85db8568d7bd1101d8670c5a72a85ad110bdf630` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/Cargo.lock` | `7d1476ddc5ee2b05a63cbb11ffd070311acebc4f` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/Cargo.toml` | `f194f49e034981bf431f5b377c28f01d5c141bb0` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/VAALIAI_PATCHES.md` | `78ee26787e2e6a063aac0b005ee1f6e3a043d779` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/src/cursor.rs` | `237f26dd20022fcf9b1cff1b7c4bfeaf706556dd` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/src/dialog.rs` | `9635b4ba23e8b14bc04219cec58b35e8c2a85339` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/src/geometry.rs` | `1f2eb476940857487388754d983297820ff83e52` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/src/gpu_renderer.rs` | `795942ca4b4c2ed76ad6bc6e3f4c5852d376cdfb` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/src/input.rs` | `150da3f7e51de2516ef0c36e35d3aa2c9a38ad6f` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/src/interaction.rs` | `aea6390142087b559b2b85a894e97dcf5a82e960` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/src/lib.rs` | `ab72671e9d394950de3e6f4233c7c24c601f5ecc` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/src/platform/runner.rs` | `4d82b1d594c2653e92f201f45cb8ae90305ec57f` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/src/platform/winit.rs` | `125173e660fc309996e6e86a82bf26efd88302ad` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/src/renderer.rs` | `ec279ebb66dce8294ad52c7dc3e44a84e6e0f8a3` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/src/scroll.rs` | `02d2f41918bbd0443f44026e9a227d136abc7f1b` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/src/text.rs` | `aefc0586176d9ae2f368bfc0579e41aefc9afbb6` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/src/text_field.rs` | `ccbcb047184168c2a2a578466dea3689a5b273d5` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/src/widgets.rs` | `82e9ef514c06c0a21525a52c6c32ab86353d71e4` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/src/window.rs` | `a761a341d4ae7b0669d0cbf5e299586329f4e2f0` |
| VAALI-STUDIO-DAW | `vendor/everty-ui/tests/app_runner_scenario.rs` | `77afb3cf31dc998302f42b828de320f2c7fa474f` |

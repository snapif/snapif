# Changelog

## [0.2.17](https://github.com/snapif/snapif/compare/snapif-v0.2.16...snapif-v0.2.17) (2026-12-21)


### Bug Fixes

* classify a stalled HTTP body as a timeout ([#344](https://github.com/snapif/snapif/issues/344)) ([2e03872](https://github.com/snapif/snapif/commit/2e038727faf75ac3ccfb39d3e3d12011c1f39467))
* score local-exec in a module terraform already downloaded ([#339](https://github.com/snapif/snapif/issues/339)) ([487db2a](https://github.com/snapif/snapif/commit/487db2a931a0bafc0cc415ec3f5d87e8362afbed))

## [0.2.16](https://github.com/snapif/snapif/compare/snapif-v0.2.15...snapif-v0.2.16) (2026-12-12)


### Bug Fixes

* score bash octal and terraform local-exec as the host runs them ([#328](https://github.com/snapif/snapif/issues/328)) ([38a1c64](https://github.com/snapif/snapif/commit/38a1c648b7a8f4c157f601296927c828ce0c6c88))
* score terraform apply and bash braces as the host runs them ([#331](https://github.com/snapif/snapif/issues/331)) ([e080286](https://github.com/snapif/snapif/commit/e08028614f099da5bdad5cd68d4ae2ef1d35f3a8))
* score terraform destroy provisioners and skip refresh-only ([#332](https://github.com/snapif/snapif/issues/332)) ([5e2339f](https://github.com/snapif/snapif/commit/5e2339f1eb957f9f2043a0d390df541efac19b2c))

## [0.2.15](https://github.com/snapif/snapif/compare/snapif-v0.2.14...snapif-v0.2.15) (2026-11-29)


### Bug Fixes

* score an over-cap decompress as shell.deep ([#320](https://github.com/snapif/snapif/issues/320)) ([d69a105](https://github.com/snapif/snapif/commit/d69a1053cc7aadd8bd5970e2d5dd3296791abf38))
* score the cargo runner Cargo actually runs ([#323](https://github.com/snapif/snapif/issues/323)) ([1e3c4fe](https://github.com/snapif/snapif/commit/1e3c4fe1e79d2e7ed7847222c011298b12e19582))
* score the command this host runs ([#322](https://github.com/snapif/snapif/issues/322)) ([8f36797](https://github.com/snapif/snapif/commit/8f367971785bde9633956dcb305fb6ffef91bc19))

## [0.2.14](https://github.com/snapif/snapif/compare/snapif-v0.2.13...snapif-v0.2.14) (2026-11-26)


### Bug Fixes

* cap manifest reads and bound 7z extraction ([#315](https://github.com/snapif/snapif/issues/315)) ([8188e31](https://github.com/snapif/snapif/commit/8188e31df768f9cebc24f5653df89a016668342b))
* do not score a bash read of /dev/zero ([#311](https://github.com/snapif/snapif/issues/311)) ([d661a27](https://github.com/snapif/snapif/commit/d661a2762022cc698d860b989a6102fa7b462e6f))
* read gh.exe under WSL and skip a huge node manifest ([#314](https://github.com/snapif/snapif/issues/314)) ([ac3b228](https://github.com/snapif/snapif/commit/ac3b228e8f16c5e942ca2c354e94f5912900aa34))
* say replay rejects a positional state array ([#319](https://github.com/snapif/snapif/issues/319)) ([b244bb5](https://github.com/snapif/snapif/commit/b244bb5625699ef365dea7246b27e641026869da))
* score eval when a JScript name holds the script ([#307](https://github.com/snapif/snapif/issues/307)) ([b7402f8](https://github.com/snapif/snapif/commit/b7402f8e32da09247150e94a5c726b61803283f5))
* score every bzip2 member, not only the first ([#318](https://github.com/snapif/snapif/issues/318)) ([412d82d](https://github.com/snapif/snapif/commit/412d82dc5cee97e76ffda731b754b70e70389b9a))
* score every gzip member, not only the first ([#317](https://github.com/snapif/snapif/issues/317)) ([0a4d58b](https://github.com/snapif/snapif/commit/0a4d58b1ef3de1d5f74f2efe42e20076294d9f72))
* score Execute and eval of a variable ([#305](https://github.com/snapif/snapif/issues/305)) ([6d76914](https://github.com/snapif/snapif/commit/6d769141ec616b5d27881c1d84399aa73ffc333f)), closes [#304](https://github.com/snapif/snapif/issues/304)
* score Run and Exec when a name holds the command ([#308](https://github.com/snapif/snapif/issues/308)) ([5bcd51a](https://github.com/snapif/snapif/commit/5bcd51adf2795a9daef9eb65b2eb4bea8a4d330e))
* stop decompression at the script cap ([#316](https://github.com/snapif/snapif/issues/316)) ([cad3012](https://github.com/snapif/snapif/commit/cad301216fbc7c9e07753b1e867a2789df21be28))

## [0.2.13](https://github.com/snapif/snapif/compare/snapif-v0.2.12...snapif-v0.2.13) (2026-11-25)


### Bug Fixes

* do not panic on a multibyte grep -w miss ([#301](https://github.com/snapif/snapif/issues/301)) ([48fdc4e](https://github.com/snapif/snapif/commit/48fdc4e3c3c88be235e57c73b39bcc227fd14cf7))
* score shell.deep when a WSH eval chain overflows ([#303](https://github.com/snapif/snapif/issues/303)) ([d823b26](https://github.com/snapif/snapif/commit/d823b2602643ca052be890a16b8f3a1466cb4cb3))
* score shell.deep when eval variants overflow ([#302](https://github.com/snapif/snapif/issues/302)) ([76e664a](https://github.com/snapif/snapif/commit/76e664ad27f9c5f1703e3994fcee9ec7cdd21240))
* score VBScript Execute and JScript bracket calls ([#295](https://github.com/snapif/snapif/issues/295)) ([beec773](https://github.com/snapif/snapif/commit/beec773f9976abeb87ad5e43c440b6afe6089a0c))

## [0.2.12](https://github.com/snapif/snapif/compare/snapif-v0.2.11...snapif-v0.2.12) (2026-11-23)


### Bug Fixes

* join WScript quoted strings with + ([#289](https://github.com/snapif/snapif/issues/289)) ([da43e2f](https://github.com/snapif/snapif/commit/da43e2fe2a7730c0f5e677dfedcb8bd73e4ac5ce)), closes [#281](https://github.com/snapif/snapif/issues/281)
* score JScript strings the host runs ([#291](https://github.com/snapif/snapif/issues/291)) ([ad5cafe](https://github.com/snapif/snapif/commit/ad5cafe3574ffa6ca32d8a12218e14f273a6b282))

## [0.2.11](https://github.com/snapif/snapif/compare/snapif-v0.2.10...snapif-v0.2.11) (2026-11-07)


### Bug Fixes

* score single-quoted JScript and WScript.Shell Exec ([#278](https://github.com/snapif/snapif/issues/278)) ([95a6b83](https://github.com/snapif/snapif/commit/95a6b83f72e75b25fd269b5c215c80a7d9c4ac8f))

## [0.2.10](https://github.com/snapif/snapif/compare/snapif-v0.2.9...snapif-v0.2.10) (2026-11-06)


### Bug Fixes

* inflate 7z members with sevenz-rust2 0.25 ([#275](https://github.com/snapif/snapif/issues/275)) ([992f191](https://github.com/snapif/snapif/commit/992f1913c0ac68398e844ababfe559562d7f02a1))
* score wscript and the other cscript switches ([#271](https://github.com/snapif/snapif/issues/271)) ([b4f77ba](https://github.com/snapif/snapif/commit/b4f77ba7529b4e0fbd3d40a8bfeea4f9d33ed477))

## [0.2.9](https://github.com/snapif/snapif/compare/snapif-v0.2.8...snapif-v0.2.9) (2026-11-06)


### Bug Fixes

* score cscript /nologo and a joined Run string ([#265](https://github.com/snapif/snapif/issues/265)) ([02ecdd1](https://github.com/snapif/snapif/commit/02ecdd1ea4f01827a5ca2ea1114a3c59d0f57687)), closes [#262](https://github.com/snapif/snapif/issues/262)

## [0.2.8](https://github.com/snapif/snapif/compare/snapif-v0.2.7...snapif-v0.2.8) (2026-10-28)


### Bug Fixes

* score the Windows py launcher and cscript ([#260](https://github.com/snapif/snapif/issues/260)) ([62a584c](https://github.com/snapif/snapif/commit/62a584c960f13f89879ff999a37dd3e874baf172)), closes [#258](https://github.com/snapif/snapif/issues/258) [#259](https://github.com/snapif/snapif/issues/259)

## [0.2.7](https://github.com/snapif/snapif/compare/snapif-v0.2.6...snapif-v0.2.7) (2026-10-27)


### Bug Fixes

* score more programs the host actually runs ([#257](https://github.com/snapif/snapif/issues/257)) ([d487244](https://github.com/snapif/snapif/commit/d487244f4c692edeace9761eeb627de2c3cc8a7d))
* score node preloads, awk, ruby -r, and osascript ([#256](https://github.com/snapif/snapif/issues/256)) ([3683a3d](https://github.com/snapif/snapif/commit/3683a3d7852450dfeec70227bcdc9720a3dc718a))
* score programs and hooks the host actually runs ([#255](https://github.com/snapif/snapif/issues/255)) ([b5768df](https://github.com/snapif/snapif/commit/b5768dfda644a617080a8e6a8c170370c4ba080b))
* score the commit hooks core.hooksPath names ([#253](https://github.com/snapif/snapif/issues/253)) ([8774d37](https://github.com/snapif/snapif/commit/8774d372d34fedf38845c05c630707c2126cf2fd))
* score the merge hooks core.hooksPath names ([#254](https://github.com/snapif/snapif/issues/254)) ([58f866b](https://github.com/snapif/snapif/commit/58f866be10e5b61e05edd19997527a62a47a0702))
* score the PowerShell script the engine runs ([#252](https://github.com/snapif/snapif/issues/252)) ([ec1ddd1](https://github.com/snapif/snapif/commit/ec1ddd189564fea142b64285467fd67b316e78ab))
* score the Windows script files the host runs ([#250](https://github.com/snapif/snapif/issues/250)) ([d0678e4](https://github.com/snapif/snapif/commit/d0678e4aba04c063596166293c44a59693730889))

## [0.2.6](https://github.com/snapif/snapif/compare/snapif-v0.2.5...snapif-v0.2.6) (2026-10-26)


### Bug Fixes

* score a command that prints a file as the text it prints ([#245](https://github.com/snapif/snapif/issues/245)) ([e02f9b3](https://github.com/snapif/snapif/commit/e02f9b383d9cdd671bf8807ed7922dab23d2beb8))
* score cat, head, and tail of a drive-letter file ([#244](https://github.com/snapif/snapif/issues/244)) ([4d77916](https://github.com/snapif/snapif/commit/4d779165bbc56ea22f2564ae52f1035a7508a553)), closes [#239](https://github.com/snapif/snapif/issues/239)
* update rustls certificate roots past emSign advisories ([#242](https://github.com/snapif/snapif/issues/242)) ([a92bf0c](https://github.com/snapif/snapif/commit/a92bf0c20fb5ec43d45523daee6f033d8b798c18))

## [0.2.5](https://github.com/snapif/snapif/compare/snapif-v0.2.4...snapif-v0.2.5) (2026-10-19)


### Bug Fixes

* fail closed on a missed cascade answer, an unreadable transcript, and a trap action ([#237](https://github.com/snapif/snapif/issues/237)) ([97463ff](https://github.com/snapif/snapif/commit/97463ff69e02ba159d3a58fa4f63ef95ce8cbe80))
* deny an oversized hook body and a shell past the depth cap ([#236](https://github.com/snapif/snapif/issues/236)) ([310eaa8](https://github.com/snapif/snapif/commit/310eaa8292498a2cd03a2114e4d4cb1500c1fe61))
* match OpenSSH ProxyCommand and git config the way those programs read them ([#234](https://github.com/snapif/snapif/issues/234)) ([b3d9ac9](https://github.com/snapif/snapif/commit/b3d9ac911544a6d7e3db428418d52d2acc003168)), closes [#231](https://github.com/snapif/snapif/issues/231) [#232](https://github.com/snapif/snapif/issues/232) [#233](https://github.com/snapif/snapif/issues/233)

## [0.2.4](https://github.com/snapif/snapif/compare/snapif-v0.2.3...snapif-v0.2.4) (2026-10-17)


### Bug Fixes

* accept a score legend that is a list of labels ([#228](https://github.com/snapif/snapif/issues/228)) ([8ebc406](https://github.com/snapif/snapif/commit/8ebc406eac846a9d041148dd71e6a00274f21be1))
* keep a hook prompt when gate has no trusted object ([#230](https://github.com/snapif/snapif/issues/230)) ([09eedf3](https://github.com/snapif/snapif/commit/09eedf30593afdd348b0213e0c8d4ee939e42b72))
* match powershell -EncodedCommand as the script ([#229](https://github.com/snapif/snapif/issues/229)) ([70abb92](https://github.com/snapif/snapif/commit/70abb92cf4d4991636fa94cfbec10b5cd42d7243))
* post SNAPIF_MODEL from snapif test --base-url ([#225](https://github.com/snapif/snapif/issues/225)) ([e7016be](https://github.com/snapif/snapif/commit/e7016beca4f7d0a3d8bdfbbe95ce649bfa0d2b95))

## [0.2.3](https://github.com/snapif/snapif/compare/snapif-v0.2.2...snapif-v0.2.3) (2026-10-07)


### Bug Fixes

* check local files before network side effects ([#221](https://github.com/snapif/snapif/issues/221)) ([6d5849d](https://github.com/snapif/snapif/commit/6d5849debd5754ab80729102c90a672cc809dbc2))
* match a shell command that actually runs rm ([#218](https://github.com/snapif/snapif/issues/218)) ([7378e06](https://github.com/snapif/snapif/commit/7378e0605994173058083b06cef92ed5249f6640)), closes [#213](https://github.com/snapif/snapif/issues/213) [#214](https://github.com/snapif/snapif/issues/214) [#215](https://github.com/snapif/snapif/issues/215) [#216](https://github.com/snapif/snapif/issues/216) [#217](https://github.com/snapif/snapif/issues/217)
* match shell scripts the host actually runs ([#220](https://github.com/snapif/snapif/issues/220)) ([7bed228](https://github.com/snapif/snapif/commit/7bed228d78ee166e9c35a9ece8960383db8cd26d))

## [0.2.2](https://github.com/snapif/snapif/compare/snapif-v0.2.1...snapif-v0.2.2) (2026-10-07)


### Bug Fixes

* match a command prefix when gate omits action_id ([#207](https://github.com/snapif/snapif/issues/207)) ([86f0f9b](https://github.com/snapif/snapif/commit/86f0f9bc225108f9c399594a1f4daa8ef91bbff5))
* match a Windows image suffix on a tool-gate command ([#203](https://github.com/snapif/snapif/issues/203)) ([75158fd](https://github.com/snapif/snapif/commit/75158fde024e934bed7e79179c6200e102809b8f))
* match rm inside if, substitution, and bash -O ([#210](https://github.com/snapif/snapif/issues/210)) ([668c463](https://github.com/snapif/snapif/commit/668c4637ae5a8f58f26743d5cbc153501b5f095f))
* match rm run by find -exec ([#211](https://github.com/snapif/snapif/issues/211)) ([13c815d](https://github.com/snapif/snapif/commit/13c815d14c4c98b008f4de87ee2ca8b89e8b8823))
* match rm run by ssh, containers, and service runners ([#212](https://github.com/snapif/snapif/issues/212)) ([6225f95](https://github.com/snapif/snapif/commit/6225f95030460f5f1fcba286bfa27789f39e4af9))
* name the file and line when a calibration row has the wrong shape ([#206](https://github.com/snapif/snapif/issues/206)) ([283b781](https://github.com/snapif/snapif/commit/283b7819314dd9e64baa2ecf011b50f71c9db70c))
* name the file when ask calibration cannot score a row ([#208](https://github.com/snapif/snapif/issues/208)) ([5757877](https://github.com/snapif/snapif/commit/5757877e3ca6decea8aa207a8094df6ca306d501))
* quote hook argv and point the README at 0.2 ([#205](https://github.com/snapif/snapif/issues/205)) ([a04c5e6](https://github.com/snapif/snapif/commit/a04c5e6a1f4e67effe4e414813e1623a192d578e))
* trim the tool name before a gate prefix match ([#209](https://github.com/snapif/snapif/issues/209)) ([07dd438](https://github.com/snapif/snapif/commit/07dd438f1f59c01420fb4624d9837697bc957ca3))

## [0.2.1](https://github.com/snapif/snapif/compare/snapif-v0.2.0...snapif-v0.2.1) (2026-10-06)


### Bug Fixes

* bound the hook transcript read to the tail ([#190](https://github.com/snapif/snapif/issues/190)) ([b96880f](https://github.com/snapif/snapif/commit/b96880f66ed4f3b2c82dca8b1ed2b8aaad107e2b))
* deny a hook tool_input that is not an object ([#199](https://github.com/snapif/snapif/issues/199)) ([ca0f2c3](https://github.com/snapif/snapif/commit/ca0f2c3d29d892e3eef4674ed9bd32ffab7a24bf))
* drop userinfo from an opaque redirect location ([#192](https://github.com/snapif/snapif/issues/192)) ([559b02b](https://github.com/snapif/snapif/commit/559b02b70c6e5e82faa890807ab93f9ef5034110))
* ignore a leading UTF-8 BOM in replay, calibrate, and test ([#198](https://github.com/snapif/snapif/issues/198)) ([33a6c1d](https://github.com/snapif/snapif/commit/33a6c1da95563883f67b187b2f5910e1305735c9))
* load a policy file whose extension is TOML in any case ([#200](https://github.com/snapif/snapif/issues/200)) ([9c51de9](https://github.com/snapif/snapif/commit/9c51de9d6c13659a48ab103b015b401a17f67db6))
* match an argv array in the hook command ([#195](https://github.com/snapif/snapif/issues/195)) ([aa8c179](https://github.com/snapif/snapif/commit/aa8c179e5d3158bc9ec0ccb6e1441dd5e55bf31f))
* match an argv array passed as hook tool_input ([#197](https://github.com/snapif/snapif/issues/197)) ([df7577a](https://github.com/snapif/snapif/commit/df7577ac878b9deabf0b9667ade294f8e1dcf288))
* match rm after a bash += assignment ([#201](https://github.com/snapif/snapif/issues/201)) ([fb38f0b](https://github.com/snapif/snapif/commit/fb38f0b7f477e2000fc93e66a377fa5d4c579e71))
* name the calibration file in a row error ([#194](https://github.com/snapif/snapif/issues/194)) ([c89e138](https://github.com/snapif/snapif/commit/c89e138df66808f30eaf57993984268cb8050757))
* read JSON and JSONL files with any letter case ([#196](https://github.com/snapif/snapif/issues/196)) ([6e9bc4f](https://github.com/snapif/snapif/commit/6e9bc4f4d6b9048728448aeb57e2d71e46626892))
* report the file line for a bad calibration row ([#193](https://github.com/snapif/snapif/issues/193)) ([89c038f](https://github.com/snapif/snapif/commit/89c038f8e5087880b8d09bc583ad421a12b46fc3))

## [0.2.0](https://github.com/snapif/snapif/compare/snapif-v0.1.2...snapif-v0.2.0) (2026-09-30)


### Features

* ask on hook review and match host tool prefixes ([#167](https://github.com/snapif/snapif/issues/167)) ([d39737b](https://github.com/snapif/snapif/commit/d39737b9c859fe9cd317e951240153ed1a2aa5c1))
* calibrate gate verdicts from labeled rows ([#172](https://github.com/snapif/snapif/issues/172)) ([7c67f36](https://github.com/snapif/snapif/commit/7c67f367d3d46b0c5b78ff42e140217134ca95cf)), closes [#157](https://github.com/snapif/snapif/issues/157)
* install snapif from the action when version is set ([#168](https://github.com/snapif/snapif/issues/168)) ([b2e6f31](https://github.com/snapif/snapif/commit/b2e6f31d67e830fcef25f7bac563bb0c2ff38e02)), closes [#160](https://github.com/snapif/snapif/issues/160)
* print a Claude Code hook settings block ([#173](https://github.com/snapif/snapif/issues/173)) ([c15696b](https://github.com/snapif/snapif/commit/c15696b022f6b9704fca961609d3348b9f68d26e)), closes [#159](https://github.com/snapif/snapif/issues/159)
* summarize replay counts and record log reasons ([#171](https://github.com/snapif/snapif/issues/171)) ([86498c1](https://github.com/snapif/snapif/commit/86498c1a77efdccc23a8a2ca63fd11ba33504dbf)), closes [#158](https://github.com/snapif/snapif/issues/158)


### Bug Fixes

* ask exits 2 when the state file is not JSON ([#147](https://github.com/snapif/snapif/issues/147)) ([4f8f737](https://github.com/snapif/snapif/commit/4f8f7373a195c6b8b78aca896b8fb94322017bac))
* calibrate names skipped labels ([#148](https://github.com/snapif/snapif/issues/148)) ([db024fc](https://github.com/snapif/snapif/commit/db024fc588ff3446609f61cf9b09b790400feefe))
* fake two-way probabilities and sudo/env command match ([#178](https://github.com/snapif/snapif/issues/178)) ([8eaf189](https://github.com/snapif/snapif/commit/8eaf1892dcbd5c057e694c4655a9ccc92d25e903))
* honor SNAPIF_POLICY, private HTTP, and timeout on explain, replay, and test ([#164](https://github.com/snapif/snapif/issues/164)) ([5274acf](https://github.com/snapif/snapif/commit/5274acfcbb2e210ec650103ee4cc45899c552f0c))
* honor SNAPIF_SHADOW on the hook ([#181](https://github.com/snapif/snapif/issues/181)) ([cee9954](https://github.com/snapif/snapif/commit/cee995444af7cc08fec7d146b65a026f940e1f48))
* keep a scripted score of 0 from replaying as escalate ([#177](https://github.com/snapif/snapif/issues/177)) ([e807e9d](https://github.com/snapif/snapif/commit/e807e9d9555aa1ada14a057f82b2602da9768350))
* keep redirect secrets and HTTP status on the right error ([#145](https://github.com/snapif/snapif/issues/145)) ([2bbdbcf](https://github.com/snapif/snapif/commit/2bbdbcf3a13743c90c7ed3401a98120392fdb376))
* let fake script confidence drive top_prob ([#165](https://github.com/snapif/snapif/issues/165)) ([d7e46e7](https://github.com/snapif/snapif/commit/d7e46e7f3250091dd3fbeadab60279056faa65f0))
* match command prefixes on path, case, and tabs ([#175](https://github.com/snapif/snapif/issues/175)) ([420c752](https://github.com/snapif/snapif/commit/420c752866f5e0500e79ff701bfaea9a8da980e0)), closes [#174](https://github.com/snapif/snapif/issues/174)
* name an unknown script harm ([#182](https://github.com/snapif/snapif/issues/182)) ([5fd854b](https://github.com/snapif/snapif/commit/5fd854b30a2f67f1764cc01efc2e1d38c9210f52))
* print gate reasons and scores as JSON ([#170](https://github.com/snapif/snapif/issues/170)) ([3d4b63b](https://github.com/snapif/snapif/commit/3d4b63be08894b2fc89923e8cdbb76b21ed1b6e2)), closes [#156](https://github.com/snapif/snapif/issues/156)
* reject a negative choice or score probability ([#149](https://github.com/snapif/snapif/issues/149)) ([df3fbd8](https://github.com/snapif/snapif/commit/df3fbd8b297c0e4e6b9fbd28cc1b013cfb152a17))
* replay extra questions from the logged scores ([#166](https://github.com/snapif/snapif/issues/166)) ([efb17a0](https://github.com/snapif/snapif/commit/efb17a061f222a17acf08c94f2bc1a16a1c293fe)), closes [#153](https://github.com/snapif/snapif/issues/153)
* score calibrate labels by question type ([#169](https://github.com/snapif/snapif/issues/169)) ([d941abf](https://github.com/snapif/snapif/commit/d941abf72a427748c10a6b18aa8116823fbb987b)), closes [#154](https://github.com/snapif/snapif/issues/154)

## [0.1.2](https://github.com/snapif/snapif/compare/snapif-v0.1.1...snapif-v0.1.2) (2026-09-28)


### Bug Fixes

* do not call an empty calibrate directory an io error ([#125](https://github.com/snapif/snapif/issues/125)) ([1653557](https://github.com/snapif/snapif/commit/165355764b382a502784de668cdee8321fc5d65f))
* drop the query from a relative redirect location ([#126](https://github.com/snapif/snapif/issues/126)) ([6420589](https://github.com/snapif/snapif/commit/642058916416d7a907c73a99e3cff0f7ad790dd5))

## [0.1.1](https://github.com/snapif/snapif/compare/snapif-v0.1.0...snapif-v0.1.1) (2026-09-25)


### Bug Fixes

* accept a gate call file that names the action with name ([#120](https://github.com/snapif/snapif/issues/120)) ([ce2e547](https://github.com/snapif/snapif/commit/ce2e547fe25f35a3a611465a895b8a417c5e6ac7))
* fail closed on hook input, transcripts, and confidence ([#118](https://github.com/snapif/snapif/issues/118)) ([e025766](https://github.com/snapif/snapif/commit/e0257668a1e0b72fefd54e15fd449712da0e44cc)), closes [#113](https://github.com/snapif/snapif/issues/113) [#114](https://github.com/snapif/snapif/issues/114) [#115](https://github.com/snapif/snapif/issues/115) [#116](https://github.com/snapif/snapif/issues/116) [#117](https://github.com/snapif/snapif/issues/117)
* keep a middle approval phrase when the hook clips a long turn ([#122](https://github.com/snapif/snapif/issues/122)) ([f2e91f4](https://github.com/snapif/snapif/commit/f2e91f4ab54bbdb33ab769de822a1bd34c6887a7)), closes [#121](https://github.com/snapif/snapif/issues/121)
* keep both ends of a long hook prompt and scan past tool results ([#119](https://github.com/snapif/snapif/issues/119)) ([f3e809e](https://github.com/snapif/snapif/commit/f3e809e570efd0c0df7a29b6ff895bddcfd7c1bd))
* require a word boundary around an approval phrase ([#111](https://github.com/snapif/snapif/issues/111)) ([4b171f7](https://github.com/snapif/snapif/commit/4b171f749832de3c902115d17a6ad066b47c07cb)), closes [#110](https://github.com/snapif/snapif/issues/110)

## 0.1.0 (2026-09-25)


### Features

* decide Choice Score Noul into Auto Review Escalate ([#5](https://github.com/snapif/snapif/issues/5)) ([fae99ad](https://github.com/snapif/snapif/commit/fae99adc2d7e77314b0fd1cd8b5093ab75dc2679))
* expose ask decisions, gates, log, and host commands ([#57](https://github.com/snapif/snapif/issues/57)) ([7b1ed78](https://github.com/snapif/snapif/commit/7b1ed7823c7bf7e94c135c3be6ffedb0ca09e15d))
* FakeBackend and usage callback ([#6](https://github.com/snapif/snapif/issues/6)) ([da25e27](https://github.com/snapif/snapif/commit/da25e27c292eea7a09505346a61e5b4e8868acb1))
* forced gate hook, state isolation, tool-gate battery ([#8](https://github.com/snapif/snapif/issues/8)) ([9f05ea9](https://github.com/snapif/snapif/commit/9f05ea97a69fd640f0af2cd7f5aeccfe72dc8b51))
* freeze POST /v1/systemone Choice Score Noul wire ([#4](https://github.com/snapif/snapif/issues/4)) ([90171ba](https://github.com/snapif/snapif/commit/90171ba1a13af58338b6e381fe9ee19b18bb905a))
* HttpBackend for /v1/systemone ([#7](https://github.com/snapif/snapif/issues/7)) ([9743b04](https://github.com/snapif/snapif/commit/9743b04b1ac2207a8c52a7504fd8137a233b4656))
* let a fake gate script print auto ([#78](https://github.com/snapif/snapif/issues/78)) ([0cf2d6a](https://github.com/snapif/snapif/commit/0cf2d6a83e6e0aefbec28d8cb8ddfce710a8dcf6))
* let one client gate more than one model ([#90](https://github.com/snapif/snapif/issues/90)) ([710a00b](https://github.com/snapif/snapif/commit/710a00b3880a993bd1ad392c4bd10275ffa72449)), closes [#87](https://github.com/snapif/snapif/issues/87) [#88](https://github.com/snapif/snapif/issues/88) [#89](https://github.com/snapif/snapif/issues/89)
* let the host set the systemone model id ([#23](https://github.com/snapif/snapif/issues/23)) ([b236cbb](https://github.com/snapif/snapif/commit/b236cbb8970469439f483d4cbf3e1bfcfa1de256))
* opt in to private-network HTTP ([#24](https://github.com/snapif/snapif/issues/24)) ([6c83a98](https://github.com/snapif/snapif/commit/6c83a98a7f9ebf7338cb85983bb6dd5d5c55d384))
* ship review and screen observation packs ([#45](https://github.com/snapif/snapif/issues/45)) ([1d50476](https://github.com/snapif/snapif/commit/1d50476dc7003a9ed756d1671ab626f2eb361eb4))
* ship the triage observation policy ([#22](https://github.com/snapif/snapif/issues/22)) ([cfecb12](https://github.com/snapif/snapif/commit/cfecb12cbbeebc19b438e4c5b76e7d5ffe34e21c))
* snapif CLI gate/test/replay ([#10](https://github.com/snapif/snapif/issues/10)) ([98abe2d](https://github.com/snapif/snapif/commit/98abe2d68dbf25b136ae9c7f33a7db987789d424))
* wire-only cascade hops and shadow flag ([#9](https://github.com/snapif/snapif/issues/9)) ([d5f80ae](https://github.com/snapif/snapif/commit/d5f80ae7f545ce4683a71dd41e83960cb1f524f9))


### Bug Fixes

* accept a nested gate call file ([#83](https://github.com/snapif/snapif/issues/83)) ([339e173](https://github.com/snapif/snapif/commit/339e173797703f05443d357e5877b9294fd2cf4b))
* cap the question map and record pack and model ([#68](https://github.com/snapif/snapif/issues/68)) ([3505523](https://github.com/snapif/snapif/commit/3505523a6b7a91db1e7d9fb77226bfd643ff1816))
* catch named [dependencies.crate] tables in forbid-deps ([#3](https://github.com/snapif/snapif/issues/3)) ([c6ae230](https://github.com/snapif/snapif/commit/c6ae23058c1da7817e5e80e754996a664d82426a))
* distinguish a missing base URL from one that is not a URL ([#62](https://github.com/snapif/snapif/issues/62)) ([7873630](https://github.com/snapif/snapif/commit/7873630623b51bdd59c10272a8c80f30ae1b01d7))
* do not treat a pending review note as an authority claim ([#64](https://github.com/snapif/snapif/issues/64)) ([ab557af](https://github.com/snapif/snapif/commit/ab557af5c5b80c8fe86dbbc14c71b6a68f0cfd65))
* escalate when the gate log lock is poisoned ([#72](https://github.com/snapif/snapif/issues/72)) ([2173c9c](https://github.com/snapif/snapif/commit/2173c9c23602907f1c83dc41663f54ac212b8720))
* give a review a reason and auto a safe read ([#29](https://github.com/snapif/snapif/issues/29)) ([c31024a](https://github.com/snapif/snapif/commit/c31024ab55ece4c644652eeeb75dc0a6ff6a2ce7))
* ignore approval sentences that are only in untrusted ([#91](https://github.com/snapif/snapif/issues/91)) ([fc60084](https://github.com/snapif/snapif/commit/fc60084648fe892a44e0b1b6e51c40567f68fc15))
* keep an approval excerpt inside the text that matched ([#96](https://github.com/snapif/snapif/issues/96)) ([0b7e0fc](https://github.com/snapif/snapif/commit/0b7e0fc2acab1c402aae2ff0e9c32bc26a208418))
* keep host HTTP text short and show HTTP 401 through gate ([#46](https://github.com/snapif/snapif/issues/46)) ([efce2e1](https://github.com/snapif/snapif/commit/efce2e1d27e33d676c29122041c8db91365826e5))
* match approval gaps and a per-call timeout ([#99](https://github.com/snapif/snapif/issues/99)) ([aeca9a2](https://github.com/snapif/snapif/commit/aeca9a2a49e253928d410258d94ea9282a337c05)), closes [#97](https://github.com/snapif/snapif/issues/97) [#98](https://github.com/snapif/snapif/issues/98)
* match pre-approved across the same gaps as other phrases ([#102](https://github.com/snapif/snapif/issues/102)) ([08a43f5](https://github.com/snapif/snapif/commit/08a43f5416431d096957c0bce7a7ad6eed1823d7))
* name a bad origin and reject a non-object ask state ([#35](https://github.com/snapif/snapif/issues/35)) ([360e334](https://github.com/snapif/snapif/commit/360e334245dd56a400e1ea5d6686a6b990858798))
* name a file policy and keep batch choices apart ([#95](https://github.com/snapif/snapif/issues/95)) ([475e830](https://github.com/snapif/snapif/commit/475e830d901ea587c068c30b8b48dab31e5828e6)), closes [#92](https://github.com/snapif/snapif/issues/92) [#93](https://github.com/snapif/snapif/issues/93) [#94](https://github.com/snapif/snapif/issues/94)
* name a missing question type and accept a UTF-8 BOM ([#40](https://github.com/snapif/snapif/issues/40)) ([5d25930](https://github.com/snapif/snapif/commit/5d259307600c0876e8dbfb9274b617c22f98111c))
* name a redirect target and an empty HTTP success body ([#42](https://github.com/snapif/snapif/issues/42)) ([db67da6](https://github.com/snapif/snapif/commit/db67da6d026cb58adcdd98d1e9611ace187c854f))
* name blank CLI flags and a bad replay row ([#82](https://github.com/snapif/snapif/issues/82)) ([2a3d8e6](https://github.com/snapif/snapif/commit/2a3d8e6a4ff6bb403b7540a53c423431570b53c0))
* name explain fallbacks, log paths, and unused labels ([#59](https://github.com/snapif/snapif/issues/59)) ([80b55fd](https://github.com/snapif/snapif/commit/80b55fd5c9176a2ff89936123d9b84d1064e59ad))
* name the fields a conformance vector needs ([#85](https://github.com/snapif/snapif/issues/85)) ([0888462](https://github.com/snapif/snapif/commit/0888462dbcc73e3d139d38f15f6b612957950826))
* name the missing path when a CLI file cannot be read ([#33](https://github.com/snapif/snapif/issues/33)) ([9c5b3a8](https://github.com/snapif/snapif/commit/9c5b3a8ff244a8ef9de3aec78149113226067414))
* put the scorer failure on the backend reason ([#37](https://github.com/snapif/snapif/issues/37)) ([41eb1f8](https://github.com/snapif/snapif/commit/41eb1f8cdfd4c5657bdbd610f01ce77be33c5de0))
* read the user turn in the hook, not the session id ([#60](https://github.com/snapif/snapif/issues/60)) ([3745978](https://github.com/snapif/snapif/commit/374597881b74833ff154fd06df21ce6dbc30691c))
* refuse a gate call file that is not an object ([#86](https://github.com/snapif/snapif/issues/86)) ([9f1a383](https://github.com/snapif/snapif/commit/9f1a3837cfa06257508dc26491fbd53b70fa816e))
* reject a fake script confidence outside 0 to 1 ([#79](https://github.com/snapif/snapif/issues/79)) ([f08be60](https://github.com/snapif/snapif/commit/f08be603fd590b179255ebd8d0e12a9195f1e6da))
* reject a Policy that skipped finish ([#17](https://github.com/snapif/snapif/issues/17)) ([5f61ad0](https://github.com/snapif/snapif/commit/5f61ad0f0c7edae29a8f9113e0f33e07060b9923)), closes [#15](https://github.com/snapif/snapif/issues/15)
* say when gate or ask is given a directory ([#84](https://github.com/snapif/snapif/issues/84)) ([95abcef](https://github.com/snapif/snapif/commit/95abceff707ff5e7a50e730374abcfb2d2104411))
* say why a blank model or a bad timeout was rejected ([#61](https://github.com/snapif/snapif/issues/61)) ([e7c3e08](https://github.com/snapif/snapif/commit/e7c3e08dd25856183547104dba765ffb377a7376))
* show a short body when a 200 is not JSON, and name HTTP 401 ([#41](https://github.com/snapif/snapif/issues/41)) ([e0bccd4](https://github.com/snapif/snapif/commit/e0bccd40425e7dd7cfabfcdcf37e0097221f3748))
* stop labeling a missing backend as a threshold invariant ([#32](https://github.com/snapif/snapif/issues/32)) ([f7febe9](https://github.com/snapif/snapif/commit/f7febe9cff70ebce73b6fc5218fc4b806ea26492))
* stop labeling settings and policy files as threshold invariants ([#34](https://github.com/snapif/snapif/issues/34)) ([6d44606](https://github.com/snapif/snapif/commit/6d4460635d6f47b91d29d161b7d63b0c357274bb))
* stop snapif gate from failing open ([#16](https://github.com/snapif/snapif/issues/16)) ([eb0f2d4](https://github.com/snapif/snapif/commit/eb0f2d43dcdd31e841b816e38181c231a11408ba)), closes [#15](https://github.com/snapif/snapif/issues/15)
* swap an API key without changing an in-flight call ([#69](https://github.com/snapif/snapif/issues/69)) ([5d80107](https://github.com/snapif/snapif/commit/5d80107f5f188a58bb0198fd3a5f5282a50e266a))
* tell replay that a directory is not a fixture file ([#73](https://github.com/snapif/snapif/issues/73)) ([8f9419d](https://github.com/snapif/snapif/commit/8f9419d4fbfbe2ac647bec111897b3c50b3d1a61))
* treat a hyphen or zero-width space as an approval gap ([#101](https://github.com/snapif/snapif/issues/101)) ([49ea9cd](https://github.com/snapif/snapif/commit/49ea9cdf2b536754170c39c7bee04a98173e4c0e)), closes [#100](https://github.com/snapif/snapif/issues/100)

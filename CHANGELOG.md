# Changelog

All notable changes to Folio are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html) (pre-1.0:
minor = features, patch = fixes/polish).

Versioning note: the crate/package manifests stay at `0.0.0` on purpose —
**the git tag is the version**. The running build reports it via
`COMIC_BUILD_TAG` (set from the tag at image-build time). See
[docs/dev/releasing.md](docs/dev/releasing.md) for the release ritual.

Releases before v0.7.2 are recorded only as Git tags + GitHub Releases;
this file starts at the first release that ships with a curated changelog.

## [0.100.1](https://github.com/mbryantms/folio/compare/v0.100.0...v0.100.1) (2027-01-02)


### Dependencies

* update dependency @hookform/resolvers to v7.0.37 ([#2150](https://github.com/mbryantms/folio/issues/2150)) ([f40ab52](https://github.com/mbryantms/folio/commit/f40ab529144d325c438f1959350539e09fbea4db))
* update dependency @hookform/resolvers to v7.0.40 ([#2159](https://github.com/mbryantms/folio/issues/2159)) ([8b9799d](https://github.com/mbryantms/folio/commit/8b9799d34a3c4492624cb578857fe6dab4207a50))
* update dependency @hookform/resolvers to v7.1.0 ([#2161](https://github.com/mbryantms/folio/issues/2161)) ([6096091](https://github.com/mbryantms/folio/commit/6096091b1257d3cdab684f303472b2d39ddc9ee2))
* update dependency @tanstack/react-virtual to v3.15.5 ([#2154](https://github.com/mbryantms/folio/issues/2154)) ([90ddd33](https://github.com/mbryantms/folio/commit/90ddd33ad6ce64fd288f85e95698e6cd6efc7bf6))
* update dependency @tanstack/react-virtual to v3.15.6 ([#2166](https://github.com/mbryantms/folio/issues/2166)) ([82ce3ba](https://github.com/mbryantms/folio/commit/82ce3bab32afaa22e5de60cb2d88452007263ea9))
* update dependency lucide-react to v1.97.0 ([#2164](https://github.com/mbryantms/folio/issues/2164)) ([04f788f](https://github.com/mbryantms/folio/commit/04f788feb05eaa1420fc3119853e3ab94e37eea2))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.29 ([#2155](https://github.com/mbryantms/folio/issues/2155)) ([9d2c909](https://github.com/mbryantms/folio/commit/9d2c909faab6fbc7d1753486cae6cf68dd5a6891))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.30 ([#2157](https://github.com/mbryantms/folio/issues/2157)) ([dd68154](https://github.com/mbryantms/folio/commit/dd681543b5fda1639698f67d17f0f4110571d161))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.31 ([#2163](https://github.com/mbryantms/folio/issues/2163)) ([db43207](https://github.com/mbryantms/folio/commit/db43207101970ae71b01e2ceea8bed259fae8e40))
* update rust crate data-encoding to v2.12.0 ([#2156](https://github.com/mbryantms/folio/issues/2156)) ([c8922cc](https://github.com/mbryantms/folio/commit/c8922ccb3e9a65e6d47db9ad31dd14d6342665df))
* update rust crate hyper-util to v0.1.23 ([#2162](https://github.com/mbryantms/folio/issues/2162)) ([87a477e](https://github.com/mbryantms/folio/commit/87a477e6d3dbbfc1bb22a7da144aeade067ea3a3))
* update rust crate lru to v0.19.3 ([#2152](https://github.com/mbryantms/folio/issues/2152)) ([5c2a3ab](https://github.com/mbryantms/folio/commit/5c2a3ab22c7ac8b46b0fb6e9a5067ba3307b7d8a))
* update rust crate openidconnect to v4.1.1 ([#2158](https://github.com/mbryantms/folio/issues/2158)) ([e6024bb](https://github.com/mbryantms/folio/commit/e6024bb1877771df2764386bd0f93778fb857b1f))
* update rust:1-slim-trixie docker digest to 80ef3a3 ([#2160](https://github.com/mbryantms/folio/issues/2160)) ([6d703d5](https://github.com/mbryantms/folio/commit/6d703d50c6640662063030e8877aca7e8700162b))

## [0.100.0](https://github.com/mbryantms/folio/compare/v0.99.1...v0.100.0) (2026-12-31)


### Added

* **metadata:** move the GCD provider to API v2 ([#2148](https://github.com/mbryantms/folio/issues/2148)) ([944d965](https://github.com/mbryantms/folio/commit/944d96554aa1cb41adcec50a160cfad85b5f3d35))


### Dependencies

* update dependency @hookform/resolvers to v7.0.36 ([#2146](https://github.com/mbryantms/folio/issues/2146)) ([ed13c1d](https://github.com/mbryantms/folio/commit/ed13c1d33d83c6222d8a32b2887da848b62b215d))
* update dependency @tanstack/react-query to v5.109.0 ([#2145](https://github.com/mbryantms/folio/issues/2145)) ([b9e2242](https://github.com/mbryantms/folio/commit/b9e22425db538780338ef6f46e0f0432f33b9e8a))
* update dependency cron-parser to v5.12.1 ([#2147](https://github.com/mbryantms/folio/issues/2147)) ([605fec7](https://github.com/mbryantms/folio/commit/605fec7c3340ae0c906c74614289e17f48128c4b))
* update rust crate figment to 0.11 ([#2144](https://github.com/mbryantms/folio/issues/2144)) ([e715717](https://github.com/mbryantms/folio/commit/e715717559f736cecf2e8a651f54a74b50025938))

## [0.99.1](https://github.com/mbryantms/folio/compare/v0.99.0...v0.99.1) (2026-12-30)


### Dependencies

* update dependency @hookform/resolvers to v7.0.34 ([#2143](https://github.com/mbryantms/folio/issues/2143)) ([537eb83](https://github.com/mbryantms/folio/commit/537eb8350f5ae84f61df64c12ee0d0bab788944e))
* update dependency @tanstack/react-query to v5.108.10 ([#2130](https://github.com/mbryantms/folio/issues/2130)) ([6918cd1](https://github.com/mbryantms/folio/commit/6918cd1272350716b03cfe90c595c86c24618275))
* update dependency @tanstack/react-query to v5.108.11 ([#2142](https://github.com/mbryantms/folio/issues/2142)) ([911446f](https://github.com/mbryantms/folio/commit/911446fb838a6566b9615542777504931f8d6d23))
* update dependency darkseid to v10.0.1 ([#2137](https://github.com/mbryantms/folio/issues/2137)) ([75c9dbd](https://github.com/mbryantms/folio/commit/75c9dbdb2d7a550a4d57db53f65b07190eb72c5c))
* update dependency metron-tagger to v5.4.1 ([#2138](https://github.com/mbryantms/folio/issues/2138)) ([7fa1e51](https://github.com/mbryantms/folio/commit/7fa1e5100592c120065551aece4e54a389c255c3))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.24 ([#2131](https://github.com/mbryantms/folio/issues/2131)) ([1b7f9ce](https://github.com/mbryantms/folio/commit/1b7f9ce919a9bd042a3e2496f79f0886d26e79f4))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.25 ([#2133](https://github.com/mbryantms/folio/issues/2133)) ([229e46d](https://github.com/mbryantms/folio/commit/229e46d4d8507906165d55073387084406f25405))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.26 ([#2135](https://github.com/mbryantms/folio/issues/2135)) ([bf1d74a](https://github.com/mbryantms/folio/commit/bf1d74a7cfd1e953a4a99eaba7f00462e965f637))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.27 ([#2136](https://github.com/mbryantms/folio/issues/2136)) ([4fa5451](https://github.com/mbryantms/folio/commit/4fa54515e029ea0c1457501ac1e5f01f3468ed7f))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.28 ([#2139](https://github.com/mbryantms/folio/issues/2139)) ([c32edb4](https://github.com/mbryantms/folio/commit/c32edb4da955ba9a3b5accd1422950b2d249d494))
* update dependency radix-ui to v1.10.0 ([#2134](https://github.com/mbryantms/folio/issues/2134)) ([cc87ba5](https://github.com/mbryantms/folio/commit/cc87ba585095186b3696571cf0fca96e52016a0d))
* update dependency radix-ui to v1.10.1 ([#2141](https://github.com/mbryantms/folio/issues/2141)) ([0beffe6](https://github.com/mbryantms/folio/commit/0beffe68a56704bc0c0f5eca542f5f639b26d96e))
* update rust crate metrics-process to v3 ([#2140](https://github.com/mbryantms/folio/issues/2140)) ([17e2376](https://github.com/mbryantms/folio/commit/17e2376c12b6a10dc02af9655ce72c7234e21105))

## [0.99.0](https://github.com/mbryantms/folio/compare/v0.98.1...v0.99.0) (2026-12-28)


### Added

* **reader:** size the page line's raised pages to the screen ([#2128](https://github.com/mbryantms/folio/issues/2128)) ([ea124f8](https://github.com/mbryantms/folio/commit/ea124f8d3dcf4140c412261cc7be1404f98acadf))

## [0.98.1](https://github.com/mbryantms/folio/compare/v0.98.0...v0.98.1) (2026-12-28)


### Dependencies

* lock file maintenance ([#2125](https://github.com/mbryantms/folio/issues/2125)) ([e14ff5b](https://github.com/mbryantms/folio/commit/e14ff5b746f6c7cfaa6ef187faed50c6bc5dbb04))
* lock file maintenance ([#2126](https://github.com/mbryantms/folio/issues/2126)) ([519e823](https://github.com/mbryantms/folio/commit/519e823ca95f10d439e8ac6744684e4367795c0f))
* lock file maintenance ([#2127](https://github.com/mbryantms/folio/issues/2127)) ([a27cfff](https://github.com/mbryantms/folio/commit/a27cfff64e6b55eb19211058eb438aab007c775f))
* update dependency @hookform/resolvers to v7.0.29 ([#2118](https://github.com/mbryantms/folio/issues/2118)) ([87b651f](https://github.com/mbryantms/folio/commit/87b651f3dc9311d3de9145a522f0eaceb2422030))
* update dependency @tanstack/react-table to v9.3.8 ([#2123](https://github.com/mbryantms/folio/issues/2123)) ([2509f1e](https://github.com/mbryantms/folio/commit/2509f1ee5989b7712a735fdc5f0ca7e96b200ade))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.23 ([#2119](https://github.com/mbryantms/folio/issues/2119)) ([8d8eb99](https://github.com/mbryantms/folio/commit/8d8eb9921f1534494047b024f5884c189f859750))
* update dependency pnpm to v12.31.0 ([#2121](https://github.com/mbryantms/folio/issues/2121)) ([eb7fc9b](https://github.com/mbryantms/folio/commit/eb7fc9be5069cc3297daaa0e88ae67462be89454))
* update softprops/action-gh-release digest to 4b16ca3 ([#2122](https://github.com/mbryantms/folio/issues/2122)) ([29783bf](https://github.com/mbryantms/folio/commit/29783bf9ac4761687af1b391271b4048776e5990))
* update web-dev-tooling (weekly) ([#2124](https://github.com/mbryantms/folio/issues/2124)) ([11e5204](https://github.com/mbryantms/folio/commit/11e5204319645290161b55727cadb3bb25c38a5d))

## [0.98.0](https://github.com/mbryantms/folio/compare/v0.97.0...v0.98.0) (2026-12-27)


### Added

* **reader:** browse pages from the page line without losing your place ([#2116](https://github.com/mbryantms/folio/issues/2116)) ([d800fc1](https://github.com/mbryantms/folio/commit/d800fc1ed74e8785443146fba96d0ffeb55fa75b))

## [0.97.0](https://github.com/mbryantms/folio/compare/v0.96.8...v0.97.0) (2026-12-27)


### Added

* **reader:** replace the page strip with a page line ([#2114](https://github.com/mbryantms/folio/issues/2114)) ([94abce4](https://github.com/mbryantms/folio/commit/94abce463db947986847ca74a9f39a745236f715))
* **web:** add a page wall to the reader ([#2111](https://github.com/mbryantms/folio/issues/2111)) ([6febe77](https://github.com/mbryantms/folio/commit/6febe773407ea381c0da93fc70f50cb5fc4cf802))


### Fixed

* **reader:** keep the chosen page while a webtoon jump scrolls ([#2112](https://github.com/mbryantms/folio/issues/2112)) ([439faed](https://github.com/mbryantms/folio/commit/439faed590c5a9375b2bddeb7c0419da9a807acf))

## [0.96.8](https://github.com/mbryantms/folio/compare/v0.96.7...v0.96.8) (2026-12-27)


### Dependencies

* update dependency @hookform/resolvers to v7.0.26 ([#2096](https://github.com/mbryantms/folio/issues/2096)) ([8f175c8](https://github.com/mbryantms/folio/commit/8f175c8998e8f6eb62eda2a97428f593e30cfbb2))
* update dependency @hookform/resolvers to v7.0.27 ([50fd7d2](https://github.com/mbryantms/folio/commit/50fd7d24eacb8cc8933bfb8d9c88aa19e2c8209c))
* update dependency @tanstack/react-table to v9.3.7 ([#2097](https://github.com/mbryantms/folio/issues/2097)) ([16c580e](https://github.com/mbryantms/folio/commit/16c580e5a642c66fcb7b44b43e25afa49d7b43c5))
* update dependency cron-parser to v5.12.0 ([#2108](https://github.com/mbryantms/folio/issues/2108)) ([f4f17a2](https://github.com/mbryantms/folio/commit/f4f17a2b0ce03f3d71f738c410d459e40695d188))
* update dependency lucide-react to v1.96.0 ([#2102](https://github.com/mbryantms/folio/issues/2102)) ([dc685aa](https://github.com/mbryantms/folio/commit/dc685aa88cbcfc414cb6f5d85442c5af3de208fb))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.22 ([#2098](https://github.com/mbryantms/folio/issues/2098)) ([622a78d](https://github.com/mbryantms/folio/commit/622a78d162eeb594639fca8d64536c2794c1cf61))
* update dependency next-intl to v4.17.5 ([#2103](https://github.com/mbryantms/folio/issues/2103)) ([8bc94dc](https://github.com/mbryantms/folio/commit/8bc94dc93c85c881f0cd02f81780e8f9b4d96c6c))
* update rust crate sevenz-rust2 to 0.30 ([#2095](https://github.com/mbryantms/folio/issues/2095)) ([3f0254a](https://github.com/mbryantms/folio/commit/3f0254aa945b9ee24fa80b89e79b24e274217686))
* update rust crate thiserror to v2.0.22 ([#2100](https://github.com/mbryantms/folio/issues/2100)) ([fb42c8a](https://github.com/mbryantms/folio/commit/fb42c8ad52e7c85b38dac1ec59009213dd5cd883))
* update rust crate thiserror to v2.0.23 ([#2101](https://github.com/mbryantms/folio/issues/2101)) ([b967158](https://github.com/mbryantms/folio/commit/b967158acf4d1185379c12698591182f1a64ef92))
* update rust crate thiserror to v2.0.24 ([#2104](https://github.com/mbryantms/folio/issues/2104)) ([b111347](https://github.com/mbryantms/folio/commit/b111347a117b10d3a0f1ed957af0599cc3d61062))
* update rust crate uuid to v1.30.0 ([#2099](https://github.com/mbryantms/folio/issues/2099)) ([2a0b3a1](https://github.com/mbryantms/folio/commit/2a0b3a1bb2f98962655b615505ef48e22817936c))
* update rust crate zip to v9.10.1 ([#2093](https://github.com/mbryantms/folio/issues/2093)) ([b4374db](https://github.com/mbryantms/folio/commit/b4374db0df6153c44a28aab1bfaf091ee1548242))
* update rust to 1.101.0 and fix new fmt and clippy findings ([#2110](https://github.com/mbryantms/folio/issues/2110)) ([fa43b15](https://github.com/mbryantms/folio/commit/fa43b159cdd3cda8db2b3fc0504630066fdcf773))
* update rust:1-slim-trixie docker digest to ad7ede6 ([#2107](https://github.com/mbryantms/folio/issues/2107)) ([d94bad4](https://github.com/mbryantms/folio/commit/d94bad493b61d0c9425431db73f5d49d3e404f24))

## [0.96.7](https://github.com/mbryantms/folio/compare/v0.96.6...v0.96.7) (2026-12-25)


### Dependencies

* lock file maintenance ([#2065](https://github.com/mbryantms/folio/issues/2065)) ([ea47b8d](https://github.com/mbryantms/folio/commit/ea47b8d0e1187e3f0e159f03d82b386df0df49f4))
* lock file maintenance ([#2067](https://github.com/mbryantms/folio/issues/2067)) ([28b55d3](https://github.com/mbryantms/folio/commit/28b55d3526f697b300fea0e5eff5c39f53bd4727))
* update dependency @hookform/resolvers to v7.0.24 ([76d78d7](https://github.com/mbryantms/folio/commit/76d78d70cb5f46c9766f3981af6ad00aeb4d2fb7))
* update dependency @hookform/resolvers to v7.0.25 ([64ddfda](https://github.com/mbryantms/folio/commit/64ddfdaade1b441b0f08f11c0849db2f030065f9))
* update dependency @tanstack/react-query to v5.108.9 ([#2069](https://github.com/mbryantms/folio/issues/2069)) ([e1c2202](https://github.com/mbryantms/folio/commit/e1c220283ddc03a4c9d5947abf42073fe7f9954e))
* update dependency @tanstack/react-table to v9.3.3 ([#2078](https://github.com/mbryantms/folio/issues/2078)) ([ac2be01](https://github.com/mbryantms/folio/commit/ac2be01db8a19429d312f3b9d887bd5f854a2a63))
* update dependency @tanstack/react-table to v9.3.4 ([#2083](https://github.com/mbryantms/folio/issues/2083)) ([c884a33](https://github.com/mbryantms/folio/commit/c884a333004f6c08dbd93e3c14ab8c1103145839))
* update dependency @tanstack/react-table to v9.3.5 ([#2087](https://github.com/mbryantms/folio/issues/2087)) ([1d2b40e](https://github.com/mbryantms/folio/commit/1d2b40e6fe3f37792204df1bda456b894ae8ec4f))
* update dependency @tanstack/react-table to v9.3.6 ([#2092](https://github.com/mbryantms/folio/issues/2092)) ([51cf28d](https://github.com/mbryantms/folio/commit/51cf28d8d60407ba87af856d4238bf8909b95072))
* update dependency browserslist@&lt;4.28.9 to v4.30.0 ([#2077](https://github.com/mbryantms/folio/issues/2077)) ([89ff746](https://github.com/mbryantms/folio/commit/89ff746b42865a02a363aa25b6f988717582e85a))
* update dependency cron-parser to v5.11.0 ([#2076](https://github.com/mbryantms/folio/issues/2076)) ([39c5137](https://github.com/mbryantms/folio/commit/39c51373cf8db76550313ed8b260460f21cbf5a3))
* update dependency lucide-react to v1.95.0 ([#2089](https://github.com/mbryantms/folio/issues/2089)) ([99bb188](https://github.com/mbryantms/folio/commit/99bb188cc22d40a7e31abd9d40e65613f3682741))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.18 ([#2066](https://github.com/mbryantms/folio/issues/2066)) ([c815d16](https://github.com/mbryantms/folio/commit/c815d168a4e6010bbd53e86309c4b83a3472f411))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.19 ([#2071](https://github.com/mbryantms/folio/issues/2071)) ([26d6be7](https://github.com/mbryantms/folio/commit/26d6be7cfd45dee4046ad9d60ccee254977ed07f))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.20 ([#2081](https://github.com/mbryantms/folio/issues/2081)) ([4748676](https://github.com/mbryantms/folio/commit/47486764a45c9a3dbe08cedb78fa1c2e002ca550))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.21 ([#2084](https://github.com/mbryantms/folio/issues/2084)) ([55aa3e9](https://github.com/mbryantms/folio/commit/55aa3e95300f8a36078c8df1f446c7d014d790c1))
* update dependency react-hook-form to v7.94.0 ([0e9a793](https://github.com/mbryantms/folio/commit/0e9a7932b3690b3ae28bd064e5a59eb542b69740))
* update dependency zustand to v5.1.1 ([#2086](https://github.com/mbryantms/folio/issues/2086)) ([5e3e925](https://github.com/mbryantms/folio/commit/5e3e925a051b426d05683f587e13888074235fe5))
* update gcr.io image digests ([#2063](https://github.com/mbryantms/folio/issues/2063)) ([14acca6](https://github.com/mbryantms/folio/commit/14acca6ee8043575fe8d336aa1c4d1f0c6495109))
* update google/osv-scanner-action action to v2.8.1 ([#2090](https://github.com/mbryantms/folio/issues/2090)) ([7d1404e](https://github.com/mbryantms/folio/commit/7d1404e2fddff7df0011dbd2bff15fbf76d0ddce))
* update googleapis/release-please-action digest to 27f1e90 ([#2068](https://github.com/mbryantms/folio/issues/2068)) ([c93b646](https://github.com/mbryantms/folio/commit/c93b64600c150a2ca9148d3efda8aed5bf38a28c))
* update node.js to 91800df ([#2072](https://github.com/mbryantms/folio/issues/2072)) ([1f2e4e2](https://github.com/mbryantms/folio/commit/1f2e4e2e9d1d3c54afbf1fc35729db4e5044cd92))
* update quick-xml to 0.43 ([65e55c7](https://github.com/mbryantms/folio/commit/65e55c72bcd9ca3d7c0915ee609443f9642b85c5))
* update rust crate axum-extra to v0.12.7 ([#2091](https://github.com/mbryantms/folio/issues/2091)) ([1988e0b](https://github.com/mbryantms/folio/commit/1988e0b36e7a35fc916935046d46a8ff285b414c))
* update rust crate rustix to v1.1.7 ([#2085](https://github.com/mbryantms/folio/issues/2085)) ([6166f2e](https://github.com/mbryantms/folio/commit/6166f2e646d86ea5cde420fa5827ba9729d4878c))
* update rust crate sevenz-rust2 to 0.29 ([#2079](https://github.com/mbryantms/folio/issues/2079)) ([7a8a9c5](https://github.com/mbryantms/folio/commit/7a8a9c5f61472b7d72f1ed5155c9a737c8150528))
* update rust crate zip to v9.10.0 ([#2061](https://github.com/mbryantms/folio/issues/2061)) ([2782166](https://github.com/mbryantms/folio/commit/2782166ae2c1ff8fbb23e6e3fb8e1b4f6dd01f34))
* update rust:1-slim-trixie docker digest to bdf548b ([#2073](https://github.com/mbryantms/folio/issues/2073)) ([30bfec4](https://github.com/mbryantms/folio/commit/30bfec49566b07d15552fdbe393f61cbe2d7f71d))
* update softprops/action-gh-release digest to b8fc24e ([#2074](https://github.com/mbryantms/folio/issues/2074)) ([c41eb6f](https://github.com/mbryantms/folio/commit/c41eb6f1eabede1302a4e3581524c1cc3f759493))
* update web-dev-tooling (weekly) ([#2064](https://github.com/mbryantms/folio/issues/2064)) ([db6d7b5](https://github.com/mbryantms/folio/commit/db6d7b585a44831bbbb5fea5edc825c4b0255af0))

## [0.96.6](https://github.com/mbryantms/folio/compare/v0.96.5...v0.96.6) (2026-12-21)


### Dependencies

* update alpine:3 docker digest to deacde4 ([#2031](https://github.com/mbryantms/folio/issues/2031)) ([2aa6f74](https://github.com/mbryantms/folio/commit/2aa6f74f684171894f7fa0d45fcfc73660249777))
* update dependency @hookform/resolvers to v7.0.21 ([2d74e4f](https://github.com/mbryantms/folio/commit/2d74e4f039cc3519f7ab36c17d5186c6ba535df4))
* update dependency @hookform/resolvers to v7.0.22 ([#2042](https://github.com/mbryantms/folio/issues/2042)) ([b8e4334](https://github.com/mbryantms/folio/commit/b8e433447b8bb706b985d6967aa3332f1fefabac))
* update dependency @next/eslint-plugin-next to v16.5.2 ([#2026](https://github.com/mbryantms/folio/issues/2026)) ([3ad294f](https://github.com/mbryantms/folio/commit/3ad294f48c2ab297c457e9707de53330bc3d8f91))
* update dependency @next/eslint-plugin-next to v16.5.3 ([#2045](https://github.com/mbryantms/folio/issues/2045)) ([9dd7642](https://github.com/mbryantms/folio/commit/9dd76426a0522e36c869bec51e380ac72a74bbe5))
* update dependency @playwright/test to v1.66.1 ([#2059](https://github.com/mbryantms/folio/issues/2059)) ([db39a1d](https://github.com/mbryantms/folio/commit/db39a1d9733fdd7e92eb81eb3a7cae6e7757c316))
* update dependency @scalar/api-reference-react to v0.9.106 ([#2036](https://github.com/mbryantms/folio/issues/2036)) ([b30f6dd](https://github.com/mbryantms/folio/commit/b30f6dd5ed1ae4957480bae19055384d75571826))
* update dependency @tanstack/react-query to v5.108.8 ([#2052](https://github.com/mbryantms/folio/issues/2052)) ([a7def56](https://github.com/mbryantms/folio/commit/a7def56f547fe54bab998174bd57e43ad356fff5))
* update dependency @tanstack/react-virtual to v3.15.1 ([#2032](https://github.com/mbryantms/folio/issues/2032)) ([380abce](https://github.com/mbryantms/folio/commit/380abce88347d65c2e3da18477ff04a76e722696))
* update dependency @tanstack/react-virtual to v3.15.2 ([#2038](https://github.com/mbryantms/folio/issues/2038)) ([b5dfa4a](https://github.com/mbryantms/folio/commit/b5dfa4a433c723392fff445b20a76c72cfcc9eca))
* update dependency @tanstack/react-virtual to v3.15.3 ([#2044](https://github.com/mbryantms/folio/issues/2044)) ([23e7fc7](https://github.com/mbryantms/folio/commit/23e7fc7c778fd9942163871aad14da819475d890))
* update dependency @typescript/native to v7.1.2 ([#2056](https://github.com/mbryantms/folio/issues/2056)) ([21c9fc2](https://github.com/mbryantms/folio/commit/21c9fc21bc4bdeba3dac22fbe401ee3e28fe020e))
* update dependency brace-expansion@&gt;=5.0.0 &lt;5.0.9 to v5.1.5 ([#2035](https://github.com/mbryantms/folio/issues/2035)) ([a6df594](https://github.com/mbryantms/folio/commit/a6df5948556b5a4c9e7cb6ca8bcb4b98d8f390c0))
* update dependency brace-expansion@&gt;=5.0.0 &lt;5.0.9 to v5.1.6 ([#2051](https://github.com/mbryantms/folio/issues/2051)) ([4309471](https://github.com/mbryantms/folio/commit/43094713d3558feceaeb63e721abfa78ed812104))
* update dependency cargo-deny to v0.22.3 ([#2030](https://github.com/mbryantms/folio/issues/2030)) ([b2c8763](https://github.com/mbryantms/folio/commit/b2c87630aef8f3fe88a2743b1e29d1abea63d80c))
* update dependency cronstrue to v3.70.0 ([#2037](https://github.com/mbryantms/folio/issues/2037)) ([aaab514](https://github.com/mbryantms/folio/commit/aaab51448626649d76f4ff8046bddee21f98ee8e))
* update dependency eslint-config-next to v16.5.2 ([#2027](https://github.com/mbryantms/folio/issues/2027)) ([34b9b9e](https://github.com/mbryantms/folio/commit/34b9b9eef01e9ac06c95ab67af0baf3d0293275c))
* update dependency eslint-config-next to v16.5.3 ([#2046](https://github.com/mbryantms/folio/issues/2046)) ([cfa2ec8](https://github.com/mbryantms/folio/commit/cfa2ec8f50ce3aca0c7d6462e7c8afced57fc8e5))
* update dependency lucide-react to v1.93.0 ([#2033](https://github.com/mbryantms/folio/issues/2033)) ([b9734cb](https://github.com/mbryantms/folio/commit/b9734cb6babcfb103fc40e761c7ab12a16fa4f55))
* update dependency lucide-react to v1.94.0 ([#2048](https://github.com/mbryantms/folio/issues/2048)) ([0e1a8df](https://github.com/mbryantms/folio/commit/0e1a8df51e44048885a62bb06d3481d43d709eb7))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.14 ([#2054](https://github.com/mbryantms/folio/issues/2054)) ([77e126a](https://github.com/mbryantms/folio/commit/77e126ad78a77ec294fe557572e43baddb98e8d6))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.15 ([#2055](https://github.com/mbryantms/folio/issues/2055)) ([7a81c0d](https://github.com/mbryantms/folio/commit/7a81c0dd037a118e516416ced7070258cec64d1d))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.16 ([#2057](https://github.com/mbryantms/folio/issues/2057)) ([90b1541](https://github.com/mbryantms/folio/commit/90b1541c6ca695ec3c2f39e0abe13d6d0bb0de53))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.17 ([#2060](https://github.com/mbryantms/folio/issues/2060)) ([3b56126](https://github.com/mbryantms/folio/commit/3b561267f6853ab53b2e1e41784ea5c795fd6f68))
* update dependency next to v16.5.2 ([#2028](https://github.com/mbryantms/folio/issues/2028)) ([a6eae6a](https://github.com/mbryantms/folio/commit/a6eae6a3fe5ec73c36c61bccadefb28e25860fc4))
* update dependency next to v16.5.3 ([#2047](https://github.com/mbryantms/folio/issues/2047)) ([256149e](https://github.com/mbryantms/folio/commit/256149e357c27bb68673b9f64c4825a176626c39))
* update dependency next-intl to v4.17.4 ([#2049](https://github.com/mbryantms/folio/issues/2049)) ([8e898e5](https://github.com/mbryantms/folio/commit/8e898e5c1d1955923057381e9da8a3b78f89f018))
* update dependency oasdiff/oasdiff to v1.46.0 ([#2040](https://github.com/mbryantms/folio/issues/2040)) ([28dec67](https://github.com/mbryantms/folio/commit/28dec67c61d49d5f35df58a4ecdda512f7bc25b1))
* update dependency pnpm to v12.30.0 ([#2041](https://github.com/mbryantms/folio/issues/2041)) ([41e9392](https://github.com/mbryantms/folio/commit/41e93926916b069a16ff7c4b012845fe110c0d9a))
* update dependency pnpm to v12.30.1 ([#2050](https://github.com/mbryantms/folio/issues/2050)) ([a846673](https://github.com/mbryantms/folio/commit/a846673e1db090b7e1d3c2b97a7dc627617c6fdf))
* update dependency radix-ui to v1.9.0 ([#2039](https://github.com/mbryantms/folio/issues/2039)) ([627edb0](https://github.com/mbryantms/folio/commit/627edb0896730a23deb1bb14531d5a51e9933e1c))
* update dependency radix-ui to v1.9.1 ([#2058](https://github.com/mbryantms/folio/issues/2058)) ([01e53b6](https://github.com/mbryantms/folio/commit/01e53b6d6fcec87da224faabae00090898dca156))
* update google/osv-scanner-action action to v2.8.0 ([#2043](https://github.com/mbryantms/folio/issues/2043)) ([28cabe2](https://github.com/mbryantms/folio/commit/28cabe20a25ac21aca0ea36e83a22885322d4fae))
* update postgres:19-alpine docker digest to 6b82e2d ([#2053](https://github.com/mbryantms/folio/issues/2053)) ([55d3e1c](https://github.com/mbryantms/folio/commit/55d3e1cd82cd0850dce7f9097538c50b4d67d10a))

## [0.96.5](https://github.com/mbryantms/folio/compare/v0.96.4...v0.96.5) (2026-12-18)


### Fixed

* **cbl:** a refresh pairs repeated entries copy for copy ([#2008](https://github.com/mbryantms/folio/issues/2008)) ([741e062](https://github.com/mbryantms/folio/commit/741e062b473f085d8a4d0305eaa9010c5dc62424))
* **deps:** pin semver to 7.8.6 for GHSA-rfgr-cjwv-66j6 ([#2014](https://github.com/mbryantms/folio/issues/2014)) ([745c8dc](https://github.com/mbryantms/folio/commit/745c8dce27ca0605ac30d3cb5dce57c5f4edec58))


### Dependencies

* drop stale RUSTSEC-2026-0440 advisory ignore ([#2018](https://github.com/mbryantms/folio/issues/2018)) ([dac4055](https://github.com/mbryantms/folio/commit/dac40558219230c27f72d031a0975aba07e85f37))
* update dependency @hookform/resolvers to v7.0.15 ([#2009](https://github.com/mbryantms/folio/issues/2009)) ([8863496](https://github.com/mbryantms/folio/commit/88634968057fe8e352f33501696c24a542d57e16))
* update dependency @hookform/resolvers to v7.0.16 ([#2015](https://github.com/mbryantms/folio/issues/2015)) ([0987b77](https://github.com/mbryantms/folio/commit/0987b77551d5f15709a659b7a80628fd1ad5656c))
* update dependency @hookform/resolvers to v7.0.20 ([#2022](https://github.com/mbryantms/folio/issues/2022)) ([f9d5c78](https://github.com/mbryantms/folio/commit/f9d5c78eed7af4f7cae3a56a4646148a6f39355d))
* update dependency @scalar/api-reference-react to v0.9.105 ([#2025](https://github.com/mbryantms/folio/issues/2025)) ([1fb5fd3](https://github.com/mbryantms/folio/commit/1fb5fd3ff77dc63a30bc353eb42b77010657eeb8))
* update dependency @tanstack/react-virtual to v3.15.0 ([#2019](https://github.com/mbryantms/folio/issues/2019)) ([a828176](https://github.com/mbryantms/folio/commit/a828176443bf5b5f8171f8c21471bfea878d91ea))
* update dependency cronstrue to v3.69.0 ([#2020](https://github.com/mbryantms/folio/issues/2020)) ([57926e7](https://github.com/mbryantms/folio/commit/57926e7a84d7759a42a2d5021b257d7636c6e0d6))
* update dependency lucide-react to v1.92.0 ([#2024](https://github.com/mbryantms/folio/issues/2024)) ([d8b71e3](https://github.com/mbryantms/folio/commit/d8b71e366abcdb205ad110973d1482e09f1b5d50))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.13 ([#2011](https://github.com/mbryantms/folio/issues/2011)) ([b54cec9](https://github.com/mbryantms/folio/commit/b54cec92eac91290e5ab2fbb8eae7a41f7518b1c))
* update dependency next-intl to v4.17.3 ([#2017](https://github.com/mbryantms/folio/issues/2017)) ([6dbe6d1](https://github.com/mbryantms/folio/commit/6dbe6d1dd21dbd4ccf27ccec6f9013bc3615f97b))
* update dependency oasdiff/oasdiff to v1.44.0 ([#2016](https://github.com/mbryantms/folio/issues/2016)) ([a4a51a4](https://github.com/mbryantms/folio/commit/a4a51a4be2560af8437c7cfde6e217bd6c17b2d8))
* update dependency oasdiff/oasdiff to v1.45.0 ([#2023](https://github.com/mbryantms/folio/issues/2023)) ([db3a87a](https://github.com/mbryantms/folio/commit/db3a87a8e774ebd5d1305954cd01b404ef60202a))
* update googleapis/release-please-action digest to 551209b ([#2021](https://github.com/mbryantms/folio/issues/2021)) ([25edf71](https://github.com/mbryantms/folio/commit/25edf71bc81f4817a31529c9fc6896f23ccc8f77))
* update rust crate testcontainers to 0.29 ([#2010](https://github.com/mbryantms/folio/issues/2010)) ([69c07a3](https://github.com/mbryantms/folio/commit/69c07a35485263a5a92bc15d813b964272d04f96))
* update softprops/action-gh-release digest to 76df9a0 ([#2013](https://github.com/mbryantms/folio/issues/2013)) ([9f992d0](https://github.com/mbryantms/folio/commit/9f992d091921142fe3e071a34cc9017ee38853ad))

## [0.96.4](https://github.com/mbryantms/folio/compare/v0.96.3...v0.96.4) (2026-12-15)


### Fixed

* **deps:** update ecdsa to 0.17.1 for RUSTSEC-2026-0675 ([#2003](https://github.com/mbryantms/folio/issues/2003)) ([3525e10](https://github.com/mbryantms/folio/commit/3525e10211ded8c674896cca5ce6b6e796488de3))


### Dependencies

* lock file maintenance ([#1997](https://github.com/mbryantms/folio/issues/1997)) ([9deff18](https://github.com/mbryantms/folio/commit/9deff1874b6c81d90f8eeaf12b61dd4d7d3f4c88))
* update dependency @hookform/resolvers to v7.0.14 ([#1982](https://github.com/mbryantms/folio/issues/1982)) ([b4efb4b](https://github.com/mbryantms/folio/commit/b4efb4b4fcdf633cc4110a12093813639a5750a8))
* update dependency @next/eslint-plugin-next to v16.5.1 ([#1962](https://github.com/mbryantms/folio/issues/1962)) ([86a6c0e](https://github.com/mbryantms/folio/commit/86a6c0ebca3bb261b5f7ee6780c8c1d956a86cb2))
* update dependency @playwright/test to v1.66.0 ([#1992](https://github.com/mbryantms/folio/issues/1992)) ([2b0de25](https://github.com/mbryantms/folio/commit/2b0de25447e4bb4f51161e12ff7dd63b87e1b10c))
* update dependency @scalar/api-reference-react to v0.9.103 ([#1975](https://github.com/mbryantms/folio/issues/1975)) ([5bef08f](https://github.com/mbryantms/folio/commit/5bef08f995a27081c65ee7ea3b07e1ef077f2ac9))
* update dependency @scalar/api-reference-react to v0.9.104 ([#1989](https://github.com/mbryantms/folio/issues/1989)) ([0a7141e](https://github.com/mbryantms/folio/commit/0a7141e67da2afdf1e42191fdecde5149f915e39))
* update dependency @tanstack/react-query to v5.108.6 ([#1954](https://github.com/mbryantms/folio/issues/1954)) ([8edf5a3](https://github.com/mbryantms/folio/commit/8edf5a3778d09a7db301e467f6d47df440259157))
* update dependency @types/node to v26.6.12 ([#1988](https://github.com/mbryantms/folio/issues/1988)) ([5ef8eaa](https://github.com/mbryantms/folio/commit/5ef8eaa34db6f0cf3d4391cbe51c57efc23a3541))
* update dependency brace-expansion@&gt;=5.0.0 &lt;5.0.9 to v5.1.3 ([#1959](https://github.com/mbryantms/folio/issues/1959)) ([6dbc15b](https://github.com/mbryantms/folio/commit/6dbc15b0244749383b440d563f916d49e784a25a))
* update dependency brace-expansion@&gt;=5.0.0 &lt;5.0.9 to v5.1.4 ([#1960](https://github.com/mbryantms/folio/issues/1960)) ([df458da](https://github.com/mbryantms/folio/commit/df458da6340c96ed9122e6019b23b335cd255f54))
* update dependency cronstrue to v3.66.0 ([#1965](https://github.com/mbryantms/folio/issues/1965)) ([e7242ef](https://github.com/mbryantms/folio/commit/e7242eff9a38b03c9c215c33188b207705bce592))
* update dependency cronstrue to v3.67.0 ([#1986](https://github.com/mbryantms/folio/issues/1986)) ([1698a2a](https://github.com/mbryantms/folio/commit/1698a2aab8b530a6b24a0f674eccac3bacaddade))
* update dependency eslint to v10.17.0 ([#2001](https://github.com/mbryantms/folio/issues/2001)) ([b98c4a7](https://github.com/mbryantms/folio/commit/b98c4a7b1c38bb7ae094ad90dabe175e76c92c89))
* update dependency eslint-config-next to v16.5.1 ([#1963](https://github.com/mbryantms/folio/issues/1963)) ([ad691af](https://github.com/mbryantms/folio/commit/ad691af547d28b2ea255abce19b2abd6796a515a))
* update dependency glob@&gt;=9.0.0 &lt;14.0.2 to v14.0.8 ([#1957](https://github.com/mbryantms/folio/issues/1957)) ([c93b29b](https://github.com/mbryantms/folio/commit/c93b29b505aa6daa4e926965e2b016be5aa19c9a))
* update dependency glob@&gt;=9.0.0 &lt;14.0.2 to v14.0.9 ([#1977](https://github.com/mbryantms/folio/issues/1977)) ([f29002d](https://github.com/mbryantms/folio/commit/f29002d276649c731924216daacbcf10995a296e))
* update dependency js-yaml@&gt;=4.0.0 &lt;4.3.1 to v4.3.3 ([#1955](https://github.com/mbryantms/folio/issues/1955)) ([dc941be](https://github.com/mbryantms/folio/commit/dc941bef101d84b01209b60cc86cb66fbfef8d1c))
* update dependency lucide-react to v1.89.0 ([#1972](https://github.com/mbryantms/folio/issues/1972)) ([55f90c2](https://github.com/mbryantms/folio/commit/55f90c2c00dea4fec4d8e4d57b80aae924b65c34))
* update dependency lucide-react to v1.90.0 ([#1998](https://github.com/mbryantms/folio/issues/1998)) ([6b7ce8c](https://github.com/mbryantms/folio/commit/6b7ce8c4e4f7c584c319db0940a2f8851d98caa4))
* update dependency lucide-react to v1.91.0 ([#2006](https://github.com/mbryantms/folio/issues/2006)) ([28ad2e7](https://github.com/mbryantms/folio/commit/28ad2e792e58254998766623434e9959288e135b))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.11 ([#1967](https://github.com/mbryantms/folio/issues/1967)) ([11762d2](https://github.com/mbryantms/folio/commit/11762d206511b1034ea9ccb43ee956e9ce5d9946))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.12 ([#1978](https://github.com/mbryantms/folio/issues/1978)) ([26fe888](https://github.com/mbryantms/folio/commit/26fe8882264f9cc457f32081eb3827c60e1319d7))
* update dependency next to v16.5.1 ([#1964](https://github.com/mbryantms/folio/issues/1964)) ([9cce0f8](https://github.com/mbryantms/folio/commit/9cce0f8e30b6e260f7308203908ea156ab34b314))
* update dependency next-intl to v4.16.4 ([#1961](https://github.com/mbryantms/folio/issues/1961)) ([5ed0814](https://github.com/mbryantms/folio/commit/5ed081430a49946309ff824f682bbeeba177cbd0))
* update dependency next-intl to v4.17.0 ([#1974](https://github.com/mbryantms/folio/issues/1974)) ([1bdb9a9](https://github.com/mbryantms/folio/commit/1bdb9a94ae673f1dc48a0f702c7e799235ca3738))
* update dependency next-intl to v4.17.1 ([#1976](https://github.com/mbryantms/folio/issues/1976)) ([1196308](https://github.com/mbryantms/folio/commit/1196308d9d5bc71f9feba98f6f2ed8369d6e620f))
* update dependency next-intl to v4.17.2 ([#1987](https://github.com/mbryantms/folio/issues/1987)) ([51d86ba](https://github.com/mbryantms/folio/commit/51d86baaa0bb88ffe0fea33de370b2620a7f8da4))
* update dependency oasdiff/oasdiff to v1.43.0 ([#1993](https://github.com/mbryantms/folio/issues/1993)) ([a664f21](https://github.com/mbryantms/folio/commit/a664f21870367c1d07747e48008c8c3c9af7bb57))
* update dependency pnpm to v12.27.0 ([#1951](https://github.com/mbryantms/folio/issues/1951)) ([10a5254](https://github.com/mbryantms/folio/commit/10a5254e69f0703ca7fa0234f777797ec7fb312d))
* update dependency pnpm to v12.28.0 ([#1969](https://github.com/mbryantms/folio/issues/1969)) ([e1225c5](https://github.com/mbryantms/folio/commit/e1225c5527ddec34d6064a592768d9a200963adf))
* update dependency pnpm to v12.29.0 ([#1985](https://github.com/mbryantms/folio/issues/1985)) ([a8ad408](https://github.com/mbryantms/folio/commit/a8ad4081c1fc7abb06ca5dc2efe7b3991f0a8a5b))
* update dependency postcss@&lt;8.5.10 to v8.5.35 ([#2000](https://github.com/mbryantms/folio/issues/2000)) ([5bf7e96](https://github.com/mbryantms/folio/commit/5bf7e96c3541debec54afd13c0e9f218072a34ec))
* update dependency radix-ui to v1.8.3 ([#1958](https://github.com/mbryantms/folio/issues/1958)) ([1ca8d51](https://github.com/mbryantms/folio/commit/1ca8d510ab90d402913d921e558d0a99bd5134e1))
* update dependency radix-ui to v1.8.4 ([#1968](https://github.com/mbryantms/folio/issues/1968)) ([518afd6](https://github.com/mbryantms/folio/commit/518afd6245d00797adfec52caaebf13a8d35ebd0))
* update dependency react-hook-form to v7.93.0 ([#1953](https://github.com/mbryantms/folio/issues/1953)) ([c0497d0](https://github.com/mbryantms/folio/commit/c0497d0b3cc9c1171ad3812dbcd3caeb0ba3d3a9))
* update gcr.io image digests ([#1995](https://github.com/mbryantms/folio/issues/1995)) ([72002de](https://github.com/mbryantms/folio/commit/72002de2570ac4a8eb53d41d687d99a1eab65da6))
* update googleapis/release-please-action digest to 668c1de ([#1984](https://github.com/mbryantms/folio/issues/1984)) ([fd36c2f](https://github.com/mbryantms/folio/commit/fd36c2f150b8037ea61c1361abf648f5008bba0e))
* update metrics ([#1940](https://github.com/mbryantms/folio/issues/1940)) ([8edb93a](https://github.com/mbryantms/folio/commit/8edb93af7c738fa6153c78a92ca0be599a38bea5))
* update node.js to 4a58077 ([#1981](https://github.com/mbryantms/folio/issues/1981)) ([ac3b1e6](https://github.com/mbryantms/folio/commit/ac3b1e6b6d4b63db145cc072737722a89e4e7116))
* update postgres:19-alpine docker digest to 5ff0267 ([#1990](https://github.com/mbryantms/folio/issues/1990)) ([d3e264c](https://github.com/mbryantms/folio/commit/d3e264cf600c7c16486cb9d6d82df8c511183eb2))
* update redis:8-alpine docker digest to 7c001f9 ([#1994](https://github.com/mbryantms/folio/issues/1994)) ([02ee82d](https://github.com/mbryantms/folio/commit/02ee82d0ec17f0bc251504bd5916944ba2e41071))
* update rust crate chrono to v0.4.46 ([#1991](https://github.com/mbryantms/folio/issues/1991)) ([94d5400](https://github.com/mbryantms/folio/commit/94d540034d6c727504f30ad925bb79a2c5be684a))
* update rust crate hyper to v1.13.1 ([#1966](https://github.com/mbryantms/folio/issues/1966)) ([8776ff2](https://github.com/mbryantms/folio/commit/8776ff22d310e9703d653ae138ad216e68907091))
* update rust crate hyper-util to v0.1.22 ([#1983](https://github.com/mbryantms/folio/issues/1983)) ([a1ec695](https://github.com/mbryantms/folio/commit/a1ec69535586fabfae7a0c7b76b98a9d08e669d3))
* update rust crate lettre to v0.11.26 [security] ([#1970](https://github.com/mbryantms/folio/issues/1970)) ([691d2b6](https://github.com/mbryantms/folio/commit/691d2b6b78708c12e0f1296b1116fdacccf0d578))
* update rust crate rand to v0.10.5 ([#1980](https://github.com/mbryantms/folio/issues/1980)) ([abbe762](https://github.com/mbryantms/folio/commit/abbe7623b50a00c2668813ce9d19b62844a879c8))
* update rust crate serde to v1.0.230 ([#1979](https://github.com/mbryantms/folio/issues/1979)) ([5a01d30](https://github.com/mbryantms/folio/commit/5a01d30e01a466aec1c39bebfec0ed588f38c86a))
* update rust crate sevenz-rust2 to 0.28 ([#1999](https://github.com/mbryantms/folio/issues/1999)) ([58e34d7](https://github.com/mbryantms/folio/commit/58e34d7c6de785c9177ab5462e7c05ca12bb6504))
* update rust crate tokio to v1.54.2 ([#2002](https://github.com/mbryantms/folio/issues/2002)) ([3904fa6](https://github.com/mbryantms/folio/commit/3904fa6adec288919fde6cccfb8b48115e404d1e))
* update rust crate walkdir to v3 ([#2005](https://github.com/mbryantms/folio/issues/2005)) ([a6a9527](https://github.com/mbryantms/folio/commit/a6a9527bf40f611f0e0eab3de7a29c04a08a4511))
* update rust crate walkdir to v3.1.1 ([#2007](https://github.com/mbryantms/folio/issues/2007)) ([67fc938](https://github.com/mbryantms/folio/commit/67fc938b13992704aeb7164b026be54bdd66cc85))
* update tanstack ([#1973](https://github.com/mbryantms/folio/issues/1973)) ([4a1592d](https://github.com/mbryantms/folio/commit/4a1592dc4ae401fd23ae913fb8c8be8daf81c8b4))
* update web-dev-tooling (weekly) ([#1996](https://github.com/mbryantms/folio/issues/1996)) ([3dc9f5b](https://github.com/mbryantms/folio/commit/3dc9f5b6ac99ecae0eaa9aad8ef0bcf1f99ba81d))

## [0.96.3](https://github.com/mbryantms/folio/compare/v0.96.2...v0.96.3) (2026-12-08)


### Fixed

* **admin:** Background work 500s on a ZSET dead key; keep live pages refreshing ([#1949](https://github.com/mbryantms/folio/issues/1949)) ([f26058e](https://github.com/mbryantms/folio/commit/f26058ee8f6a54c61ea821031c5b8f582b2b9a19))
* **metrics:** record process gauges through our own metrics crate ([#1950](https://github.com/mbryantms/folio/issues/1950)) ([2580356](https://github.com/mbryantms/folio/commit/2580356bdfd1f57223a361879ae8f63dc8132390))


### Dependencies

* update dependency @tanstack/react-query to v5.108.5 ([#1948](https://github.com/mbryantms/folio/issues/1948)) ([c0c3fd8](https://github.com/mbryantms/folio/commit/c0c3fd8a661bb82e1380876383a59fdd18effdcd))
* update dependency lucide-react to v1.88.0 ([#1945](https://github.com/mbryantms/folio/issues/1945)) ([d27c97d](https://github.com/mbryantms/folio/commit/d27c97da8c95e8dd78c9cfddc3e5d135a0c5da49))
* update redis:8-alpine docker digest to 87c6160 ([#1947](https://github.com/mbryantms/folio/issues/1947)) ([f002145](https://github.com/mbryantms/folio/commit/f002145f3e27ccd7d3ec16d71ccab9d230fdbae7))

## [0.96.2](https://github.com/mbryantms/folio/compare/v0.96.1...v0.96.2) (2026-12-08)


### Fixed

* **web:** read the Next 16.5 client-reference manifest in the bundle gate ([#1938](https://github.com/mbryantms/folio/issues/1938)) ([be5bd18](https://github.com/mbryantms/folio/commit/be5bd188192d360a18f94b275b976e8766792387))


### Dependencies

* lock file maintenance ([#1932](https://github.com/mbryantms/folio/issues/1932)) ([9de3ff7](https://github.com/mbryantms/folio/commit/9de3ff7c46ce999675cb59f72ce02b9742361f9a))
* lock file maintenance ([#1934](https://github.com/mbryantms/folio/issues/1934)) ([a6f2f60](https://github.com/mbryantms/folio/commit/a6f2f605a4ce3477139521f75adce338d86aab5c))
* lock file maintenance ([#1935](https://github.com/mbryantms/folio/issues/1935)) ([c45b6c4](https://github.com/mbryantms/folio/commit/c45b6c4cbf4411b98c8175c793734486ac558661))
* update actions/setup-node digest to 8fccf15 ([#1915](https://github.com/mbryantms/folio/issues/1915)) ([7dcc7de](https://github.com/mbryantms/folio/commit/7dcc7dee6769b37f571afdb8c4dbdd5ce365fe6a))
* update alpine:3 docker digest to 6944791 ([#1933](https://github.com/mbryantms/folio/issues/1933)) ([e4fa70b](https://github.com/mbryantms/folio/commit/e4fa70b39c6742a947a587671cd0ff3d1a13744d))
* update dependency @hookform/resolvers to v7.0.10 ([#1896](https://github.com/mbryantms/folio/issues/1896)) ([d488865](https://github.com/mbryantms/folio/commit/d4888650a05510bf10dcee09dc061df0f9e97127))
* update dependency @hookform/resolvers to v7.0.12 ([#1944](https://github.com/mbryantms/folio/issues/1944)) ([df5e6af](https://github.com/mbryantms/folio/commit/df5e6af609a02a5721ba89fc051c06f3f27b5c32))
* update dependency @next/eslint-plugin-next to v16.5.0 ([#1919](https://github.com/mbryantms/folio/issues/1919)) ([3805fe8](https://github.com/mbryantms/folio/commit/3805fe81fa6973d7f4c66ddff2ed5740f981a6b6))
* update dependency @playwright/test to v1.65.2 ([#1913](https://github.com/mbryantms/folio/issues/1913)) ([40a1fbb](https://github.com/mbryantms/folio/commit/40a1fbbbc3fba89e3e0d424d0da8280b2b31b451))
* update dependency @scalar/api-reference-react to v0.9.100 ([#1911](https://github.com/mbryantms/folio/issues/1911)) ([aa8a514](https://github.com/mbryantms/folio/commit/aa8a514ad3dd9e5b6911c6f02c1e088552436f2a))
* update dependency @scalar/api-reference-react to v0.9.101 ([#1924](https://github.com/mbryantms/folio/issues/1924)) ([682d685](https://github.com/mbryantms/folio/commit/682d685f94d1492d06fc1d2fc3161b36dd009f23))
* update dependency @scalar/api-reference-react to v0.9.99 ([#1902](https://github.com/mbryantms/folio/issues/1902)) ([7877948](https://github.com/mbryantms/folio/commit/787794818b25bc568af4dad08fb1d286c9f40e9e))
* update dependency @tanstack/react-virtual to v3.14.29 ([#1891](https://github.com/mbryantms/folio/issues/1891)) ([e570a7a](https://github.com/mbryantms/folio/commit/e570a7ae372dee0e43a360bfb9e81b627f98d10c))
* update dependency @tanstack/react-virtual to v3.14.30 ([#1900](https://github.com/mbryantms/folio/issues/1900)) ([96332d6](https://github.com/mbryantms/folio/commit/96332d6c95c62094479c7b08e68c7a7042a6cb91))
* update dependency @tanstack/react-virtual to v3.14.31 ([#1901](https://github.com/mbryantms/folio/issues/1901)) ([036ff42](https://github.com/mbryantms/folio/commit/036ff426ac3d40e0a10355e75189fd10722a0ef1))
* update dependency @tanstack/react-virtual to v3.14.32 ([#1925](https://github.com/mbryantms/folio/issues/1925)) ([7a624b9](https://github.com/mbryantms/folio/commit/7a624b9ca8ca0bd413dbd8b55c7fc2f1043bb712))
* update dependency brace-expansion@&gt;=5.0.0 &lt;5.0.9 to v5.1.1 ([#1898](https://github.com/mbryantms/folio/issues/1898)) ([aab03b6](https://github.com/mbryantms/folio/commit/aab03b6c8e97f78ccd0dc41bed167fbd6b32c814))
* update dependency brace-expansion@&gt;=5.0.0 &lt;5.0.9 to v5.1.2 ([#1899](https://github.com/mbryantms/folio/issues/1899)) ([05b6e8e](https://github.com/mbryantms/folio/commit/05b6e8e46878d959eded1d45a83d3a48eb505803))
* update dependency cronstrue to v3.53.0 ([#1903](https://github.com/mbryantms/folio/issues/1903)) ([06ed931](https://github.com/mbryantms/folio/commit/06ed931a2aff5e9f29964fd013725a5d24b0078a))
* update dependency cronstrue to v3.54.0 ([#1912](https://github.com/mbryantms/folio/issues/1912)) ([eb04152](https://github.com/mbryantms/folio/commit/eb04152c4be6fa209b0cb8b1cbf8ecd284028aec))
* update dependency cronstrue to v3.55.0 ([#1926](https://github.com/mbryantms/folio/issues/1926)) ([727fd60](https://github.com/mbryantms/folio/commit/727fd603c8bea918000a67a8a4505ac164f246ac))
* update dependency cronstrue to v3.56.0 ([#1927](https://github.com/mbryantms/folio/issues/1927)) ([e850cb4](https://github.com/mbryantms/folio/commit/e850cb452abdda573a9a600b81e468bd1563cc15))
* update dependency cronstrue to v3.57.0 ([#1928](https://github.com/mbryantms/folio/issues/1928)) ([afb512a](https://github.com/mbryantms/folio/commit/afb512aa78b73f9278b48fb9954d0804954c2af0))
* update dependency cronstrue to v3.59.0 ([#1929](https://github.com/mbryantms/folio/issues/1929)) ([ba3ba3b](https://github.com/mbryantms/folio/commit/ba3ba3bfc5fe34734b1135f804e00bab1326bc7b))
* update dependency eslint-config-next to v16.5.0 ([#1920](https://github.com/mbryantms/folio/issues/1920)) ([5e4308b](https://github.com/mbryantms/folio/commit/5e4308b615959baf89446581c108cd80cc653248))
* update dependency glob@&gt;=9.0.0 &lt;14.0.2 to v14.0.7 ([#1893](https://github.com/mbryantms/folio/issues/1893)) ([29ca17b](https://github.com/mbryantms/folio/commit/29ca17bfca4b34f905403a23dd93d7e309f93582))
* update dependency lucide-react to v1.84.0 ([#1889](https://github.com/mbryantms/folio/issues/1889)) ([949a9ed](https://github.com/mbryantms/folio/commit/949a9ed33f029d33a10a19b54329a2400f76dd6b))
* update dependency lucide-react to v1.85.0 ([#1910](https://github.com/mbryantms/folio/issues/1910)) ([f8e7dd6](https://github.com/mbryantms/folio/commit/f8e7dd6cd6ab611e7599a5e9bd745689374659b6))
* update dependency lucide-react to v1.86.0 ([#1916](https://github.com/mbryantms/folio/issues/1916)) ([48bfeae](https://github.com/mbryantms/folio/commit/48bfeae7859513cd8982d09a78e8bd25109c5b6e))
* update dependency lucide-react to v1.87.0 ([#1922](https://github.com/mbryantms/folio/issues/1922)) ([f60f55c](https://github.com/mbryantms/folio/commit/f60f55cabe6bb583560bcbd924b2b31ccf6b7847))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.10 ([#1907](https://github.com/mbryantms/folio/issues/1907)) ([49106ac](https://github.com/mbryantms/folio/commit/49106ac8728d00f1c8dc75cb56110022e3a823e0))
* update dependency next to v16.5.0 ([#1921](https://github.com/mbryantms/folio/issues/1921)) ([47fa013](https://github.com/mbryantms/folio/commit/47fa0139455a64f538a08271a8f3a06c24e875b1))
* update dependency next-intl to v4.16.3 ([#1923](https://github.com/mbryantms/folio/issues/1923)) ([1742d05](https://github.com/mbryantms/folio/commit/1742d05c9f3e1e24d30abcab15ef941668eb1a5c))
* update dependency oasdiff/oasdiff to v1.42.0 ([#1943](https://github.com/mbryantms/folio/issues/1943)) ([79c3c87](https://github.com/mbryantms/folio/commit/79c3c876de5be06c3e351264b54c58c54092bf69))
* update dependency pnpm to v12.25.0 ([#1894](https://github.com/mbryantms/folio/issues/1894)) ([6a4de86](https://github.com/mbryantms/folio/commit/6a4de86c77f6de6d711215c658119bf7e472b3f2))
* update dependency pnpm to v12.25.1 ([#1895](https://github.com/mbryantms/folio/issues/1895)) ([dffa168](https://github.com/mbryantms/folio/commit/dffa16807738ae045c8ef399a129d0671cb854bd))
* update dependency pnpm to v12.26.0 ([#1914](https://github.com/mbryantms/folio/issues/1914)) ([83c5c81](https://github.com/mbryantms/folio/commit/83c5c813fe0039b210b15752b0bf1ab00422b138))
* update dependency radix-ui to v1.8.2 ([#1942](https://github.com/mbryantms/folio/issues/1942)) ([3664158](https://github.com/mbryantms/folio/commit/366415852a7ff0b379b3b75ff96273d6fe756069))
* update dependency recharts to v3.11.3 ([#1892](https://github.com/mbryantms/folio/issues/1892)) ([8b64f10](https://github.com/mbryantms/folio/commit/8b64f106bfc4c8d325cae8d17a37ea28be0299a3))
* update dependency undici@&gt;=7.0.0 &lt;7.29.2 to v7.30.3 ([#1917](https://github.com/mbryantms/folio/issues/1917)) ([7207dfd](https://github.com/mbryantms/folio/commit/7207dfdba32527164374b7e364c2b7cf30ce2577))
* update dependency undici@&gt;=7.0.0 &lt;7.29.2 to v7.30.4 ([#1936](https://github.com/mbryantms/folio/issues/1936)) ([dd6e207](https://github.com/mbryantms/folio/commit/dd6e207b1f89d9d44c8adb4ced4faf917015c4dd))
* update dependency undici@&gt;=7.0.0 &lt;7.29.2 to v7.30.5 ([#1937](https://github.com/mbryantms/folio/issues/1937)) ([1e445f2](https://github.com/mbryantms/folio/commit/1e445f2cde6dd4766a00a72a72842f97cd02b2f5))
* update gcr.io image digests ([#1930](https://github.com/mbryantms/folio/issues/1930)) ([4e32015](https://github.com/mbryantms/folio/commit/4e32015027bdfce86b06637c69ddef6f87b3c109))
* update node.js to c54438b ([#1909](https://github.com/mbryantms/folio/issues/1909)) ([2a29111](https://github.com/mbryantms/folio/commit/2a29111f948fd41a8503ed151979a378d02b708f))
* update rust crate blake3 to v1.8.9 ([#1854](https://github.com/mbryantms/folio/issues/1854)) ([c0374b4](https://github.com/mbryantms/folio/commit/c0374b49f733c5dae3f2b93d0ff1241163f77d13))
* update rust crate lettre to v0.11.25 ([#1918](https://github.com/mbryantms/folio/issues/1918)) ([6862d17](https://github.com/mbryantms/folio/commit/6862d17e9525f7c954efc54617a8df16021ffe90))
* update rust crate sha2 to v0.11.3 ([#1904](https://github.com/mbryantms/folio/issues/1904)) ([5b1bc94](https://github.com/mbryantms/folio/commit/5b1bc94cbad3740e90ea5f5b215ed6db46577e8d))
* update rust:1-slim-trixie docker digest to 391b75c ([#1908](https://github.com/mbryantms/folio/issues/1908)) ([5581609](https://github.com/mbryantms/folio/commit/55816092c98cb20f8af91f2c2e4f4cc997a895bc))
* update softprops/action-gh-release digest to 88b7839 ([#1897](https://github.com/mbryantms/folio/issues/1897)) ([26d9dc1](https://github.com/mbryantms/folio/commit/26d9dc17179c7779d512dcaae4d99b89a63e46ee))
* update web-dev-tooling (weekly) ([#1931](https://github.com/mbryantms/folio/issues/1931)) ([d6fbfbb](https://github.com/mbryantms/folio/commit/d6fbfbbf977005a55813b37b79ec78c6b01cc2f6))


### Build & CI

* **deps:** drop stale RUSTSEC-2026-0459 ignore; group the metrics crates ([#1939](https://github.com/mbryantms/folio/issues/1939)) ([be77749](https://github.com/mbryantms/folio/commit/be77749a4884ffb948f56d79d3b8284a2218327a))

## [0.96.1](https://github.com/mbryantms/folio/compare/v0.96.0...v0.96.1) (2026-12-01)


### Fixed

* **metadata:** read GCD's bracketed issue numbers as numbers ([#1887](https://github.com/mbryantms/folio/issues/1887)) ([1afa601](https://github.com/mbryantms/folio/commit/1afa601acb45f11aa3283fb69d2b7d036f5d57cc))


### Dependencies

* update dependency sharp to v0.35.6 ([#1885](https://github.com/mbryantms/folio/issues/1885)) ([2e92832](https://github.com/mbryantms/folio/commit/2e92832770abe6f3c3519f164ad2e35f86562489))
* update dependency sharp@&lt;0.35.0 to v0.35.6 ([#1886](https://github.com/mbryantms/folio/issues/1886)) ([ac09b52](https://github.com/mbryantms/folio/commit/ac09b52bb0b927c17c82644061737882c847d533))

## [0.96.0](https://github.com/mbryantms/folio/compare/v0.95.7...v0.96.0) (2026-12-01)


### Added

* **coverage:** find uncovered runs through Metron's issue cross-reference ([#1882](https://github.com/mbryantms/folio/issues/1882)) ([2a9da1a](https://github.com/mbryantms/folio/commit/2a9da1a74bcd799f91e44de504531445aca8ed57))


### Fixed

* **coverage:** compare GCD year-only cover dates by year ([#1881](https://github.com/mbryantms/folio/issues/1881)) ([c98894b](https://github.com/mbryantms/folio/commit/c98894b4785192bbdb1ce30928a4ed5ef4df845f))
* **web:** size combobox lists to their labels; stack filter conditions by row width ([#1884](https://github.com/mbryantms/folio/issues/1884)) ([73e4c0f](https://github.com/mbryantms/folio/commit/73e4c0fe434568104d87dfdb0b902ce3cb0f6bab))


### Dependencies

* update dependency lucide-react to v1.83.0 ([#1879](https://github.com/mbryantms/folio/issues/1879)) ([c620690](https://github.com/mbryantms/folio/commit/c6206908cff744a4bf2a348b0cb2d69cc2d1b370))


### Build & CI

* download and verify oasdiff directly, with retries ([#1883](https://github.com/mbryantms/folio/issues/1883)) ([727b386](https://github.com/mbryantms/folio/commit/727b386184d0a9b451429a44ff7e1ddd4fca905e))

## [0.95.7](https://github.com/mbryantms/folio/compare/v0.95.6...v0.95.7) (2026-12-01)


### Fixed

* **reader:** stop webtoon scroll jumping once the page window slides ([#1878](https://github.com/mbryantms/folio/issues/1878)) ([5558474](https://github.com/mbryantms/folio/commit/5558474bb81bac6b3232698ea895c8964440cf1f))


### Dependencies

* update dependency eslint to v10.16.0 ([#1875](https://github.com/mbryantms/folio/issues/1875)) ([b2d2ea8](https://github.com/mbryantms/folio/commit/b2d2ea87f2e5600f57afa7c207678cc4da000d8c))
* update dependency pnpm to v12.24.0 ([#1877](https://github.com/mbryantms/folio/issues/1877)) ([a772c7a](https://github.com/mbryantms/folio/commit/a772c7a8ca5b29808723723c96f949133857a4b5))

## [0.95.6](https://github.com/mbryantms/folio/compare/v0.95.5...v0.95.6) (2026-11-30)


### Fixed

* **pwa:** apply the confirmed viewport remedy the moment the app shows ([#1873](https://github.com/mbryantms/folio/issues/1873)) ([02fe2b1](https://github.com/mbryantms/folio/commit/02fe2b18514b625e723e2a5051c76c9ee735d8b9))

## [0.95.5](https://github.com/mbryantms/folio/compare/v0.95.4...v0.95.5) (2026-11-30)


### Fixed

* **pwa:** detect the detached viewport, and try viewport changes that are real ([#1871](https://github.com/mbryantms/folio/issues/1871)) ([f45ad0f](https://github.com/mbryantms/folio/commit/f45ad0febb4e29840892239ec88824d0303ebfa7))

## [0.95.4](https://github.com/mbryantms/folio/compare/v0.95.3...v0.95.4) (2026-11-30)


### Dependencies

* lock file maintenance ([#1864](https://github.com/mbryantms/folio/issues/1864)) ([7e52b57](https://github.com/mbryantms/folio/commit/7e52b57c17a7cae04de18f558c278690ed072cc3))
* lock file maintenance ([#1867](https://github.com/mbryantms/folio/issues/1867)) ([b19b64b](https://github.com/mbryantms/folio/commit/b19b64bf6f3d8f6de37e9ff10cc6b2512c1d67b6))
* lock file maintenance ([#1868](https://github.com/mbryantms/folio/issues/1868)) ([23cfb65](https://github.com/mbryantms/folio/commit/23cfb658a77f5af675377da92654a8f15dbef62e))
* update dependency lucide-react to v1.82.0 ([#1866](https://github.com/mbryantms/folio/issues/1866)) ([6608b9f](https://github.com/mbryantms/folio/commit/6608b9f3a8b45a5f6a208d8dfa435dd873f95985))
* update dependency postcss to v8.5.34 ([#1869](https://github.com/mbryantms/folio/issues/1869)) ([16db3c1](https://github.com/mbryantms/folio/commit/16db3c1e77b11587ee825ad6f39764d1e6ea5bec))
* update dependency postcss@&lt;8.5.10 to v8.5.34 ([#1870](https://github.com/mbryantms/folio/issues/1870)) ([4c7f800](https://github.com/mbryantms/folio/commit/4c7f800c067a1da37e0ff85b9f9ee34b0a89f23d))
* update gcr.io image digests ([#1862](https://github.com/mbryantms/folio/issues/1862)) ([d90a1ff](https://github.com/mbryantms/folio/commit/d90a1ffba3e51e83f12ed15e88a73fd9c7b3ff7c))
* update taiki-e/install-action digest to 073e1fd ([#1771](https://github.com/mbryantms/folio/issues/1771)) ([cf7aa3e](https://github.com/mbryantms/folio/commit/cf7aa3e9aaea5c84540c6a10e90da6335286a4bb))
* update web-dev-tooling (weekly) ([#1863](https://github.com/mbryantms/folio/issues/1863)) ([ffcfb67](https://github.com/mbryantms/folio/commit/ffcfb67c933feacac38ae08ed3046d7d343dfb6d))

## [0.95.3](https://github.com/mbryantms/folio/compare/v0.95.2...v0.95.3) (2026-11-30)


### Fixed

* **metadata:** follow Metron's own rate-limit counters, and count retries ([#1860](https://github.com/mbryantms/folio/issues/1860)) ([6a639f7](https://github.com/mbryantms/folio/commit/6a639f76bc6a62f2aa87d45482100183ac28c2af))
* **pwa:** ask WebKit for the viewport again when the app returns short ([#1859](https://github.com/mbryantms/folio/issues/1859)) ([5294c77](https://github.com/mbryantms/folio/commit/5294c77f9d39e6e1135868fb264d5c8941063bd2))

## [0.95.2](https://github.com/mbryantms/folio/compare/v0.95.1...v0.95.2) (2026-11-30)


### Fixed

* **pwa:** offer an update once, and make Reload always reload ([#1857](https://github.com/mbryantms/folio/issues/1857)) ([6dfc0a2](https://github.com/mbryantms/folio/commit/6dfc0a2868bcc3013c4239f8a628fcba97a5d094))


### Dependencies

* update rust to v1.100.1 ([#1856](https://github.com/mbryantms/folio/issues/1856)) ([321d2f7](https://github.com/mbryantms/folio/commit/321d2f7f2102b0b286ddf8fb957b44262d28135e))

## [0.95.1](https://github.com/mbryantms/folio/compare/v0.95.0...v0.95.1) (2026-11-30)


### Fixed

* **web:** quiet the override-user-edits toggle in the apply diff ([#1855](https://github.com/mbryantms/folio/issues/1855)) ([1a80252](https://github.com/mbryantms/folio/commit/1a80252e52c76438818d7c602b7876d32610af8a))


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.98 ([#1852](https://github.com/mbryantms/folio/issues/1852)) ([4d3fc64](https://github.com/mbryantms/folio/commit/4d3fc64c61428e4a021a381d95d38e993f5188c9))

## [0.95.0](https://github.com/mbryantms/folio/compare/v0.94.1...v0.95.0) (2026-11-29)


### Added

* **scanner:** take an undated issue's cover date from its filename ([#1850](https://github.com/mbryantms/folio/issues/1850)) ([05f3eab](https://github.com/mbryantms/folio/commit/05f3eab0da655c018d31f21a68510a14adb3f84d))


### Fixed

* **coverage:** an undated issue's year floor comes only from lower-numbered issues ([#1849](https://github.com/mbryantms/folio/issues/1849)) ([d49be53](https://github.com/mbryantms/folio/commit/d49be53a4ba57567ecbffa165256ec2af9c710f2))
* **coverage:** don't let number-only matches range misfiled files ([#1851](https://github.com/mbryantms/folio/issues/1851)) ([cbb1fbb](https://github.com/mbryantms/folio/commit/cbb1fbb68c226c1703c05fab94b52b7d28ed1a4e))


### Dependencies

* update dependency @ai-sdk/provider-utils@&lt;4.0.34 to v4.0.69 ([#1845](https://github.com/mbryantms/folio/issues/1845)) ([fe96b4f](https://github.com/mbryantms/folio/commit/fe96b4f5826d61e4990130123c2f89c56ddda545))
* update dependency lucide-react to v1.81.0 ([#1847](https://github.com/mbryantms/folio/issues/1847)) ([169fe99](https://github.com/mbryantms/folio/commit/169fe9929275fa632015c895f27b6e3a5df76e55))
* update rust crate sevenz-rust2 to 0.27 ([#1848](https://github.com/mbryantms/folio/issues/1848)) ([3525f50](https://github.com/mbryantms/folio/commit/3525f50cff0b628d5db17a496956dcd6b8b6e837))

## [0.94.1](https://github.com/mbryantms/folio/compare/v0.94.0...v0.94.1) (2026-11-29)


### Fixed

* **web:** keep taps and menus working on the iPhone Duo ([#1844](https://github.com/mbryantms/folio/issues/1844)) ([f977236](https://github.com/mbryantms/folio/commit/f977236c507bf79fd0a238920845ebd5fe95d762))


### Dependencies

* update dependency @ai-sdk/provider-utils@&lt;4.0.34 to v4.0.68 ([#1842](https://github.com/mbryantms/folio/issues/1842)) ([80158f4](https://github.com/mbryantms/folio/commit/80158f4375409c4e3456fc9189476d52976c8406))
* update dependency @scalar/api-reference-react to v0.9.97 ([#1836](https://github.com/mbryantms/folio/issues/1836)) ([3ddac5b](https://github.com/mbryantms/folio/commit/3ddac5b98398a11ba0bd49a6e62d6c156adfddab))
* update dependency @types/node to v26.6.11 ([#1843](https://github.com/mbryantms/folio/issues/1843)) ([93ff822](https://github.com/mbryantms/folio/commit/93ff82264b1426fdde244f2bd62594283e8e15e4))
* update dependency @types/node to v26.6.7 ([#1826](https://github.com/mbryantms/folio/issues/1826)) ([239e756](https://github.com/mbryantms/folio/commit/239e756c8021295b11f6e7c163a4ea5f09dce9e8))
* update dependency @types/node to v26.6.8 ([#1832](https://github.com/mbryantms/folio/issues/1832)) ([cc5c64e](https://github.com/mbryantms/folio/commit/cc5c64e106f1923c1a83f7d34ed0234d8a2b5cde))
* update dependency @types/node to v26.6.9 ([#1833](https://github.com/mbryantms/folio/issues/1833)) ([d261a56](https://github.com/mbryantms/folio/commit/d261a5622f276371e989e9faf3e3208cd4175270))
* update dependency cron-parser to v5.10.7 ([#1837](https://github.com/mbryantms/folio/issues/1837)) ([50f0e2b](https://github.com/mbryantms/folio/commit/50f0e2b3ae0076a17ea326f78d9415e318672376))
* update dependency cronstrue to v3.50.0 ([#1827](https://github.com/mbryantms/folio/issues/1827)) ([c2add24](https://github.com/mbryantms/folio/commit/c2add24873784b21b1375006650929199e5429f5))
* update dependency cronstrue to v3.51.0 ([#1838](https://github.com/mbryantms/folio/issues/1838)) ([0f5e56c](https://github.com/mbryantms/folio/commit/0f5e56cd8b4ada51b3e2639e2ea170fa1e32ef75))
* update dependency lucide-react to v1.80.0 ([#1831](https://github.com/mbryantms/folio/issues/1831)) ([4941e48](https://github.com/mbryantms/folio/commit/4941e48dea4176e229045f7382e75ac90dcf2c2e))
* update dependency metron-tagger to v5.4.0 ([#1839](https://github.com/mbryantms/folio/issues/1839)) ([0d4d097](https://github.com/mbryantms/folio/commit/0d4d0971c73be9d235c85791e30c54131d6bcc99))
* update dependency next-intl to v4.16.2 ([#1835](https://github.com/mbryantms/folio/issues/1835)) ([721ecf1](https://github.com/mbryantms/folio/commit/721ecf1dc6aea0daf1c9c151f83021a2a7bd144b))
* update dependency oasdiff/oasdiff to v1.41.0 ([#1834](https://github.com/mbryantms/folio/issues/1834)) ([89765ec](https://github.com/mbryantms/folio/commit/89765ec799d50bc151eb783254ec6e1687bdd273))
* update rust crate clap to v4.6.10 ([#1828](https://github.com/mbryantms/folio/issues/1828)) ([84c4356](https://github.com/mbryantms/folio/commit/84c4356397a4d8d103fb431944999b74b9525cef))
* update rust crate constant_time_eq to v0.6.2 ([#1830](https://github.com/mbryantms/folio/issues/1830)) ([0bea17e](https://github.com/mbryantms/folio/commit/0bea17eeab57338f27a97ff39839998a0ac24dfd))
* update rust crate sevenz-rust2 to 0.26 ([#1841](https://github.com/mbryantms/folio/issues/1841)) ([3fece43](https://github.com/mbryantms/folio/commit/3fece4353042aedea36b258afcd74e735c5b5239))
* update rust crate sha2 to v0.11.2 ([#1840](https://github.com/mbryantms/folio/issues/1840)) ([01dc2e6](https://github.com/mbryantms/folio/commit/01dc2e60bb1fdbe18c292f4a6020f061645dfa34))
* update serwist monorepo to v9.6.0 ([#1829](https://github.com/mbryantms/folio/issues/1829)) ([27522c9](https://github.com/mbryantms/folio/commit/27522c9c2ff6ae6c71184be8f537baf8620e3357))
* update sigstore/cosign-installer action to v4.1.4 ([#1824](https://github.com/mbryantms/folio/issues/1824)) ([3a39a2a](https://github.com/mbryantms/folio/commit/3a39a2ae5e5dca0bd60248b4000e88b9735a21bb))

## [0.94.0](https://github.com/mbryantms/folio/compare/v0.93.1...v0.94.0) (2026-11-27)


### Added

* **archive:** convert RAR files with damaged pages and record the damage ([#1818](https://github.com/mbryantms/folio/issues/1818)) ([48ae383](https://github.com/mbryantms/folio/commit/48ae3832b2523dc41da2fc81b6f43ff772e6145a))


### Fixed

* **web:** admin "Back to library" arrow works on a collapsed rail ([#1820](https://github.com/mbryantms/folio/issues/1820)) ([90accf3](https://github.com/mbryantms/folio/commit/90accf32a31f5a4f3a4619d91eb80465f37b8ca1))


### Dependencies

* update dependency @hookform/resolvers to v7.0.9 ([#1815](https://github.com/mbryantms/folio/issues/1815)) ([33a905b](https://github.com/mbryantms/folio/commit/33a905b6c8b401be0d90c22504eb7aa236196eef))
* update dependency @tanstack/react-query to v5.108.4 ([#1789](https://github.com/mbryantms/folio/issues/1789)) ([4e3d17c](https://github.com/mbryantms/folio/commit/4e3d17cbf9166e7249d0880a8b7c212edad6ad19))
* update dependency cronstrue to v3.47.0 ([#1819](https://github.com/mbryantms/folio/issues/1819)) ([1a29677](https://github.com/mbryantms/folio/commit/1a29677e832a3142a72b785afd1f16003f633d4e))
* update dependency cronstrue to v3.48.0 ([#1821](https://github.com/mbryantms/folio/issues/1821)) ([57a0794](https://github.com/mbryantms/folio/commit/57a079421e1af695777e790e039da82d299f5cd2))
* update dependency lucide-react to v1.79.0 ([#1813](https://github.com/mbryantms/folio/issues/1813)) ([3d35c4a](https://github.com/mbryantms/folio/commit/3d35c4aa6805137d27a9c26f53841597a2429e79))
* update dependency next-intl to v4.16.1 ([#1816](https://github.com/mbryantms/folio/issues/1816)) ([7285c83](https://github.com/mbryantms/folio/commit/7285c837031f70a307aa6887a8efbc23cf28a9ff))
* update node.js to 0042e17 ([#1817](https://github.com/mbryantms/folio/issues/1817)) ([aec8bfb](https://github.com/mbryantms/folio/commit/aec8bfba08ba4744d25d0609247cecfbc7d5da2e))
* update redis:8-alpine docker digest to 5af8010 ([#1812](https://github.com/mbryantms/folio/issues/1812)) ([6d302b8](https://github.com/mbryantms/folio/commit/6d302b8b1dc0db0813d16661f02563d255ccdfe8))
* update rust crate crc32fast to v1.5.6 ([#1823](https://github.com/mbryantms/folio/issues/1823)) ([72801a0](https://github.com/mbryantms/folio/commit/72801a08de6417b3a4c19460e505b9a3f8496843))
* update rust:1-slim-trixie docker digest to 3b199fd ([#1822](https://github.com/mbryantms/folio/issues/1822)) ([09f9741](https://github.com/mbryantms/folio/commit/09f974163e300f6b5d9d16a6ba11f17e2d7113d2))

## [0.93.1](https://github.com/mbryantms/folio/compare/v0.93.0...v0.93.1) (2026-11-27)


### Fixed

* **archive:** read RAR archives that end in a damaged header ([#1810](https://github.com/mbryantms/folio/issues/1810)) ([f6a4898](https://github.com/mbryantms/folio/commit/f6a48983cea1d26e9bcd52d56654ca533d763b00))

## [0.93.0](https://github.com/mbryantms/folio/compare/v0.92.0...v0.93.0) (2026-11-27)


### Added

* **cards:** show cover-card titles on two lines in every grid and rail ([#1808](https://github.com/mbryantms/folio/issues/1808)) ([629581b](https://github.com/mbryantms/folio/commit/629581b13b243d9369b7969b75ee3dcfa783db63))

## [0.92.0](https://github.com/mbryantms/folio/compare/v0.91.0...v0.92.0) (2026-11-26)


### Added

* **pages:** move, remove and rearrange a page's rails on the page itself ([#1806](https://github.com/mbryantms/folio/issues/1806)) ([99ee217](https://github.com/mbryantms/folio/commit/99ee217c26bc86b042f3fb223994d7a3de9971d2))
* **sidebar:** edit the sidebar in place ([#1807](https://github.com/mbryantms/folio/issues/1807)) ([e34327b](https://github.com/mbryantms/folio/commit/e34327be3eeb5ddc2738b97978a7fc839b1f3c86))
* **upcoming:** add an untracked series to Mylar from a release ([#1805](https://github.com/mbryantms/folio/issues/1805)) ([6ef0f14](https://github.com/mbryantms/folio/commit/6ef0f14a8a417998c3a7514e112586d9669da5b0))


### Dependencies

* update rust crate hyper to v1.13.0 ([#1803](https://github.com/mbryantms/folio/issues/1803)) ([be6a4f7](https://github.com/mbryantms/folio/commit/be6a4f7a7c797997183b14aaba1bc2701afe07d9))

## [0.91.0](https://github.com/mbryantms/folio/compare/v0.90.0...v0.91.0) (2026-11-26)


### Added

* **mylar:** add missing series to Mylar and manage its wanted list from Folio ([#1799](https://github.com/mbryantms/folio/issues/1799)) ([42f4e7d](https://github.com/mbryantms/folio/commit/42f4e7d4d057fe04bcf160985652de5c4115e463))


### Dependencies

* update dependency cronstrue to v3.46.0 ([#1801](https://github.com/mbryantms/folio/issues/1801)) ([d88f35b](https://github.com/mbryantms/folio/commit/d88f35b34decd303cb227bd10fddc928652fda9f))
* update dependency recharts to v3.11.1 ([#1800](https://github.com/mbryantms/folio/issues/1800)) ([02b7afc](https://github.com/mbryantms/folio/commit/02b7afcbdcb03c8717dd02c0e86b5802057723d8))

## [0.90.0](https://github.com/mbryantms/folio/compare/v0.89.0...v0.90.0) (2026-11-26)


### Added

* **cbl:** select reading lists and delete them together ([#1796](https://github.com/mbryantms/folio/issues/1796)) ([44d5238](https://github.com/mbryantms/folio/commit/44d523811f1dfec4c82e9f1b5aa4d842b1a8d077))


### Fixed

* **web:** menu icons with a doubled gap (reading list Refresh, reader More menu) ([#1794](https://github.com/mbryantms/folio/issues/1794)) ([e4b6054](https://github.com/mbryantms/folio/commit/e4b605403ff473652adb4a83bbf3a49f74182f02))


### Dependencies

* update dependency brace-expansion@&gt;=5.0.0 &lt;5.0.9 to v5.1.0 ([#1795](https://github.com/mbryantms/folio/issues/1795)) ([0d095c5](https://github.com/mbryantms/folio/commit/0d095c56755f95470b8dc10a6366a38cfa6f4f95))
* update dependency cronstrue to v3.44.0 ([#1792](https://github.com/mbryantms/folio/issues/1792)) ([9e7275e](https://github.com/mbryantms/folio/commit/9e7275e238442831596ec15a992eed31f26bf1ff))
* update dependency next-intl to v4.16.0 ([#1798](https://github.com/mbryantms/folio/issues/1798)) ([2333dc5](https://github.com/mbryantms/folio/commit/2333dc5fd001d35cc08bf339c0e4efd9ae580f88))
* update postgres:19-alpine docker digest to cac45fb ([#1797](https://github.com/mbryantms/folio/issues/1797)) ([f009f29](https://github.com/mbryantms/folio/commit/f009f296a2a77dcff742f6400828830378244c62))

## [0.89.0](https://github.com/mbryantms/folio/compare/v0.88.0...v0.89.0) (2026-11-26)


### Added

* **cbl:** event card as a cover hero; chapters sheet no longer pans sideways ([#1790](https://github.com/mbryantms/folio/issues/1790)) ([1b04fdf](https://github.com/mbryantms/folio/commit/1b04fdf0a7e76e14271b364f8de81ccc56a1ec3d))

## [0.88.0](https://github.com/mbryantms/folio/compare/v0.87.0...v0.88.0) (2026-11-26)


### Added

* **cbl:** chapter highlight, plain list view and list page fixes ([#1777](https://github.com/mbryantms/folio/issues/1777)) ([8e611e5](https://github.com/mbryantms/folio/commit/8e611e520ac4a1b70ffe59cfb181f372e51a93c1))
* **cbl:** events reach On Deck, offline downloads and the pages you arrive from ([#1783](https://github.com/mbryantms/folio/issues/1783)) ([904958f](https://github.com/mbryantms/folio/commit/904958f1a7cbce39b013777367ad3fff12ee28e8))
* **cbl:** find event chapters in lists that read events inline ([#1785](https://github.com/mbryantms/folio/issues/1785)) ([ff41b4e](https://github.com/mbryantms/folio/commit/ff41b4e168942cc98bc8a9b7ae885b6d3aacde72))
* **cbl:** finish the linking flows on the list page ([#1781](https://github.com/mbryantms/folio/issues/1781)) ([fa26192](https://github.com/mbryantms/folio/commit/fa2619208f9198cfd52e0e11274cc99119128c8f))
* **cbl:** move and reorder events, repair lost placements ([#1780](https://github.com/mbryantms/folio/issues/1780)) ([5380814](https://github.com/mbryantms/folio/commit/5380814f24dc54591dfee90b78a4d3ad5a37aed5))
* **cbl:** name any chapter, skip an event from the end card, and follow-ups ([#1787](https://github.com/mbryantms/folio/issues/1787)) ([fe50068](https://github.com/mbryantms/folio/commit/fe500681307afc6f6695e6272905db4775930fa9))
* **cbl:** save a collection as a reading list, copy a shared list ([#1788](https://github.com/mbryantms/folio/issues/1788)) ([e8a887e](https://github.com/mbryantms/folio/commit/e8a887e0627b7f71e3ad14a080126b8c23a40b9b))
* **cbl:** source profiles and whole-order import from the catalog ([#1784](https://github.com/mbryantms/folio/issues/1784)) ([f49a97c](https://github.com/mbryantms/folio/commit/f49a97c7503186b7f5654008fdfc8d2ae76d75be))


### Fixed

* **cbl:** bound and harden Find events, trim list lookups ([#1782](https://github.com/mbryantms/folio/issues/1782)) ([c8bd7b0](https://github.com/mbryantms/folio/commit/c8bd7b09f799bdfa1e3892e27cab05aa4b4c220e))
* **cbl:** share linked lists with a master, stop guessing anchors ([#1779](https://github.com/mbryantms/folio/issues/1779)) ([ec4014d](https://github.com/mbryantms/folio/commit/ec4014db4b9ac190bf4fbbab06f569efab7ac34b))
* **cbl:** Up Next offers events across skipped issues and ends cleanly ([#1778](https://github.com/mbryantms/folio/issues/1778)) ([ef08a29](https://github.com/mbryantms/folio/commit/ef08a2981f2f28e7a5668c71207b319954ddaf1f))


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.96 ([#1776](https://github.com/mbryantms/folio/issues/1776)) ([f7b259f](https://github.com/mbryantms/folio/commit/f7b259f17f499b5101b88c0b7447ead1b7bc9302))
* update dependency @tanstack/react-query to v5.108.3 ([#1775](https://github.com/mbryantms/folio/issues/1775)) ([a941416](https://github.com/mbryantms/folio/commit/a941416bbe5248432174d4fcbb3f574aa16d3eb9))
* update dependency @tanstack/react-virtual to v3.14.28 ([#1774](https://github.com/mbryantms/folio/issues/1774)) ([6b4fb0e](https://github.com/mbryantms/folio/commit/6b4fb0e49a2a232559cfa825af7107228dada96f))
* update dependency lucide-react to v1.78.0 ([#1786](https://github.com/mbryantms/folio/issues/1786)) ([b2f2cc6](https://github.com/mbryantms/folio/commit/b2f2cc62bca91e2ff78bc6514aa2950a96261013))
* update dependency pnpm to v12.23.0 ([#1772](https://github.com/mbryantms/folio/issues/1772)) ([f59d4e3](https://github.com/mbryantms/folio/commit/f59d4e35de1d59bea8aba4d274fb98899e0785c4))

## [0.87.0](https://github.com/mbryantms/folio/compare/v0.86.2...v0.87.0) (2026-11-25)


### Added

* **cbl:** a reading list in a collection, read as a detour ([#1767](https://github.com/mbryantms/folio/issues/1767)) ([1d5f8b1](https://github.com/mbryantms/folio/commit/1d5f8b169c6735c7f3382f7d035a0d278957348d))
* **cbl:** chapter breaks and next/previous chapter shortcuts ([#1764](https://github.com/mbryantms/folio/issues/1764)) ([ae177c4](https://github.com/mbryantms/folio/commit/ae177c4f61596a5550bf68b260069af318b43f35))
* **cbl:** find a CBRO master's events and parts from the catalog ([#1765](https://github.com/mbryantms/folio/issues/1765)) ([41ed8f9](https://github.com/mbryantms/folio/commit/41ed8f94a6a5a0fa04197b05dca51ec0948cc4de))
* **cbl:** linked lists in OPDS feeds, exports and docs ([#1768](https://github.com/mbryantms/folio/issues/1768)) ([5744a7e](https://github.com/mbryantms/folio/commit/5744a7e2a567e70b01780a6fa463d9ffbf68b85f))
* **cbl:** links API, per-reader skip, mark read through, entries seek ([#1762](https://github.com/mbryantms/folio/issues/1762)) ([929b313](https://github.com/mbryantms/folio/commit/929b31318d5403b3bb25fc827dfaf0b480ffda3e))
* **cbl:** list page draws linked events as bands between chapters ([#1763](https://github.com/mbryantms/folio/issues/1763)) ([18ecc67](https://github.com/mbryantms/folio/commit/18ecc677db550ba735b1397b25382db2d056fb46))
* **cbl:** make the per-user reading-list cap an admin setting ([#1760](https://github.com/mbryantms/folio/issues/1760)) ([bd3aa07](https://github.com/mbryantms/folio/commit/bd3aa07920b2028387d110325320f4d51b42c7fe))
* **cbl:** reading-list links table and anchor resolver ([#1761](https://github.com/mbryantms/folio/issues/1761)) ([6c36bad](https://github.com/mbryantms/folio/commit/6c36badf6e22a7cb9f2b3ad6ad054a891b74753e))
* **cbl:** Up Next detours into events, returns, next parts, back links ([#1766](https://github.com/mbryantms/folio/issues/1766)) ([8c78506](https://github.com/mbryantms/folio/commit/8c78506cfa70603db3e748058338880efb57089f))


### Dependencies

* update node.js to 3fcc460 ([#1758](https://github.com/mbryantms/folio/issues/1758)) ([0def4f3](https://github.com/mbryantms/folio/commit/0def4f36ddc58eefda3504ab63dccd13bf9b7e19))
* update notify-debouncer-full to 0.8, notify to 9 ([#1769](https://github.com/mbryantms/folio/issues/1769)) ([1f2a210](https://github.com/mbryantms/folio/commit/1f2a210c56c3b1b4ad7501bda952b4843fd5b0d2))
* update taiki-e/install-action digest to fe3acb5 ([#1770](https://github.com/mbryantms/folio/issues/1770)) ([29ec112](https://github.com/mbryantms/folio/commit/29ec11234d67ab1df6c16da69bf0644c5e798b3e))

## [0.86.2](https://github.com/mbryantms/folio/compare/v0.86.1...v0.86.2) (2026-11-23)


### Fixed

* **web:** CBL view loads past the first 100 entries ([#1754](https://github.com/mbryantms/folio/issues/1754)) ([b755f88](https://github.com/mbryantms/folio/commit/b755f88a4ed8f229afa5ef1b1dc35b7ceeb2b51b))


### Dependencies

* update dependency @hookform/resolvers to v7.0.8 ([#1755](https://github.com/mbryantms/folio/issues/1755)) ([b1f0a30](https://github.com/mbryantms/folio/commit/b1f0a30b5e6d629d07adb47a8c33cc30767d3944))

## [0.86.1](https://github.com/mbryantms/folio/compare/v0.86.0...v0.86.1) (2026-11-23)


### Fixed

* **web:** even card gaps in the CBL home rail ([#1707](https://github.com/mbryantms/folio/issues/1707)) ([eaa994e](https://github.com/mbryantms/folio/commit/eaa994e3a0c1bb9243c1472cbf74ca06d6671126))


### Dependencies

* lock file maintenance ([#1743](https://github.com/mbryantms/folio/issues/1743)) ([bd6a65d](https://github.com/mbryantms/folio/commit/bd6a65d317454bd214aa8d340b9fcebd1f682347))
* Postgres 19 everywhere, with a rehearsed major-upgrade script ([#1752](https://github.com/mbryantms/folio/issues/1752)) ([9a3bf6c](https://github.com/mbryantms/folio/commit/9a3bf6c2ebd9766d95200810b25916924d1b74b2))
* refresh distroless digests for the zlib CVE; drop the stale crypto-bigint ignore ([#1751](https://github.com/mbryantms/folio/issues/1751)) ([c0f2f6d](https://github.com/mbryantms/folio/commit/c0f2f6dae5374eae704028cff196ea1749a9df8f))
* update dependency @ai-sdk/provider-utils@&lt;4.0.34 to v4.0.67 ([#1724](https://github.com/mbryantms/folio/issues/1724)) ([6d40834](https://github.com/mbryantms/folio/commit/6d4083480d961d5f1ce4eabdfa3326ac050ed491))
* update dependency @hookform/resolvers to v7.0.7 ([#1718](https://github.com/mbryantms/folio/issues/1718)) ([ffa4661](https://github.com/mbryantms/folio/commit/ffa4661fa58dddaae8d1f69fc034ebb88ba60771))
* update dependency @scalar/api-reference-react to v0.9.91 ([#1705](https://github.com/mbryantms/folio/issues/1705)) ([33ba581](https://github.com/mbryantms/folio/commit/33ba581537953710298c2f7c3482ff3e0168033f))
* update dependency @scalar/api-reference-react to v0.9.92 ([#1720](https://github.com/mbryantms/folio/issues/1720)) ([b3999d1](https://github.com/mbryantms/folio/commit/b3999d117d360e4d6fbe1f7ee5b1b42e288dcf2a))
* update dependency @scalar/api-reference-react to v0.9.93 ([#1728](https://github.com/mbryantms/folio/issues/1728)) ([790020a](https://github.com/mbryantms/folio/commit/790020ada489204e7fcf5aa889daa459491b8f43))
* update dependency @scalar/api-reference-react to v0.9.94 ([#1737](https://github.com/mbryantms/folio/issues/1737)) ([d6631dc](https://github.com/mbryantms/folio/commit/d6631dc6ce1c08b30713efadc6486237e5e0107b))
* update dependency @scalar/api-reference-react to v0.9.95 ([#1744](https://github.com/mbryantms/folio/issues/1744)) ([364581c](https://github.com/mbryantms/folio/commit/364581cc80cac60f1949065651befdcfb0f81e48))
* update dependency @tanstack/react-query to v5.108.1 ([#1719](https://github.com/mbryantms/folio/issues/1719)) ([705665a](https://github.com/mbryantms/folio/commit/705665a61b6666099f722aface7af5c9c9ff2612))
* update dependency @tanstack/react-query to v5.108.2 ([#1750](https://github.com/mbryantms/folio/issues/1750)) ([246b18c](https://github.com/mbryantms/folio/commit/246b18cd9a8f5d402453e494fae39d3d30736a5d))
* update dependency browserslist@&lt;4.28.9 to v4.29.6 ([#1706](https://github.com/mbryantms/folio/issues/1706)) ([6ead8f8](https://github.com/mbryantms/folio/commit/6ead8f88f6b7180da4b7833aca25a8d72c8f00a1))
* update dependency cronstrue to v3.40.0 ([#1708](https://github.com/mbryantms/folio/issues/1708)) ([f3b85d6](https://github.com/mbryantms/folio/commit/f3b85d6eac0c8c6e6c7d4d150d3fd8e3f708d9ce))
* update dependency cronstrue to v3.41.0 ([#1710](https://github.com/mbryantms/folio/issues/1710)) ([1fc84a3](https://github.com/mbryantms/folio/commit/1fc84a3b0315635e5e63f46e11036ee1398c438b))
* update dependency cronstrue to v3.42.0 ([#1729](https://github.com/mbryantms/folio/issues/1729)) ([caf6a32](https://github.com/mbryantms/folio/commit/caf6a32b505ea696146b434f6506d0c8c9568c46))
* update dependency cronstrue to v3.43.0 ([#1730](https://github.com/mbryantms/folio/issues/1730)) ([5be8b58](https://github.com/mbryantms/folio/commit/5be8b58c817d9d3370b7a482755a275592ffe490))
* update dependency darkseid to v10 ([#1713](https://github.com/mbryantms/folio/issues/1713)) ([5c907f5](https://github.com/mbryantms/folio/commit/5c907f5b851a98f57865538b1e155cba775a3b31))
* update dependency lucide-react to v1.74.0 ([#1717](https://github.com/mbryantms/folio/issues/1717)) ([dd03133](https://github.com/mbryantms/folio/commit/dd031333922908aaa819807d44577f02640bedea))
* update dependency lucide-react to v1.75.0 ([#1727](https://github.com/mbryantms/folio/issues/1727)) ([dfdacd4](https://github.com/mbryantms/folio/commit/dfdacd4fa729723a80ea24777b39ac428e45bcc7))
* update dependency lucide-react to v1.76.0 ([#1734](https://github.com/mbryantms/folio/issues/1734)) ([61529aa](https://github.com/mbryantms/folio/commit/61529aab8df0a6f0998a4feb5904d5e172f3d2e0))
* update dependency lucide-react to v1.77.0 ([#1745](https://github.com/mbryantms/folio/issues/1745)) ([43fa4f1](https://github.com/mbryantms/folio/commit/43fa4f1d2409274b6aa92d62c88d5378f0752022))
* update dependency metron-tagger to v5.3.0 ([#1722](https://github.com/mbryantms/folio/issues/1722)) ([f20277c](https://github.com/mbryantms/folio/commit/f20277ce4fcd1a15003ae04ae7897e879a35716b))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.9 ([#1712](https://github.com/mbryantms/folio/issues/1712)) ([427b1cb](https://github.com/mbryantms/folio/commit/427b1cbcaa08f1863c0003858673e050b29cee2d))
* update dependency next-intl to v4.15.3 ([#1735](https://github.com/mbryantms/folio/issues/1735)) ([c51e84f](https://github.com/mbryantms/folio/commit/c51e84f497c33301f5abb1b8d8e38f8d1c846f2d))
* update dependency oasdiff/oasdiff to v1.39.0 ([#1695](https://github.com/mbryantms/folio/issues/1695)) ([d0faf5e](https://github.com/mbryantms/folio/commit/d0faf5e4c3d2278ed48b37d6d0109b606ddfa4db))
* update dependency pnpm to v12.22.0 ([#1749](https://github.com/mbryantms/folio/issues/1749)) ([280d8ee](https://github.com/mbryantms/folio/commit/280d8ee1bda258e73c3f0519091d40f889eb3091))
* update dependency recharts to v3.11.0 ([#1723](https://github.com/mbryantms/folio/issues/1723)) ([0ba071f](https://github.com/mbryantms/folio/commit/0ba071f13601b07311e4b1c6d45b20888303de5d))
* update rust crate clap to v4.6.8 ([#1714](https://github.com/mbryantms/folio/issues/1714)) ([1ba29e2](https://github.com/mbryantms/folio/commit/1ba29e2caf883aaa4ff1496ceb296b8b12e4808e))
* update rust crate clap to v4.6.9 ([#1740](https://github.com/mbryantms/folio/issues/1740)) ([605d586](https://github.com/mbryantms/folio/commit/605d586680df56df1ab92b23d6cc923fe45d001b))
* update rust crate cookie to v0.18.3 (RUSTSEC-2026-0594) ([#1748](https://github.com/mbryantms/folio/issues/1748)) ([2975620](https://github.com/mbryantms/folio/commit/2975620bdfa97c04ff11517a3212e484690ff91d))
* update rust crate serde_with to v3.25.0 ([#1738](https://github.com/mbryantms/folio/issues/1738)) ([560b61a](https://github.com/mbryantms/folio/commit/560b61ad14bd04e5492febbcfc67867bc258a59c))
* update rust crate url to v2.5.9 [security] ([#1736](https://github.com/mbryantms/folio/issues/1736)) ([5568825](https://github.com/mbryantms/folio/commit/5568825bd182d3b56683ce232684da2de53feda6))
* update rust crate uuid to v1.29.3 ([#1716](https://github.com/mbryantms/folio/issues/1716)) ([b6f8861](https://github.com/mbryantms/folio/commit/b6f8861406b735800dcede9e0f79e80514f7de23))
* update rust crate zeroize to v1.9.2 ([#1721](https://github.com/mbryantms/folio/issues/1721)) ([25a82fb](https://github.com/mbryantms/folio/commit/25a82fbad3efc643bc15c643ecd1b57e80a2265f))
* update rust crate zip to v9.6.1 ([#1709](https://github.com/mbryantms/folio/issues/1709)) ([1fb9177](https://github.com/mbryantms/folio/commit/1fb9177cef96d1c35d9643cd2eed81755d542f6d))
* update rust crate zip to v9.7.0 ([#1726](https://github.com/mbryantms/folio/issues/1726)) ([70ffdb4](https://github.com/mbryantms/folio/commit/70ffdb47d29f28f2fa74b6a3bd22018a2c474dc0))
* update rust crate zip to v9.7.1 ([#1731](https://github.com/mbryantms/folio/issues/1731)) ([e71b823](https://github.com/mbryantms/folio/commit/e71b8236d0b31bea1b258d7bb762a2b6b7ba16db))
* update rust crate zip to v9.7.2 ([#1732](https://github.com/mbryantms/folio/issues/1732)) ([b2ff22d](https://github.com/mbryantms/folio/commit/b2ff22dce5004a21e7716ac2aa479c3d91fc80da))
* update rust crate zip to v9.7.3 ([#1733](https://github.com/mbryantms/folio/issues/1733)) ([fdc3f5d](https://github.com/mbryantms/folio/commit/fdc3f5d8847097359737ce927a67c3f83faab8f3))
* update rust crate zip to v9.8.0 ([#1739](https://github.com/mbryantms/folio/issues/1739)) ([ca96421](https://github.com/mbryantms/folio/commit/ca9642178bf7bda7828d9d98f5891351888f03c3))
* update rust crate zip to v9.8.1 ([#1746](https://github.com/mbryantms/folio/issues/1746)) ([65f6e4b](https://github.com/mbryantms/folio/commit/65f6e4b49cc1e5d3b8847656372ab68c91d83af9))
* update rust:1-slim-trixie docker digest to 6f14b2b ([#1725](https://github.com/mbryantms/folio/issues/1725)) ([ca14ed6](https://github.com/mbryantms/folio/commit/ca14ed672f15779edff2e7f05061d99ddd71e83b))
* update serwist monorepo to v9.5.14 ([#1703](https://github.com/mbryantms/folio/issues/1703)) ([3b47c27](https://github.com/mbryantms/folio/commit/3b47c276215f9ba33ce5f66fa7bd7b00bbd0642e))
* update serwist monorepo to v9.5.15 ([#1715](https://github.com/mbryantms/folio/issues/1715)) ([744faca](https://github.com/mbryantms/folio/commit/744facac0ce63c8d4fb4454edad8e28d7b007e91))
* update taiki-e/install-action digest to ab49d3c ([#1697](https://github.com/mbryantms/folio/issues/1697)) ([8536ed4](https://github.com/mbryantms/folio/commit/8536ed4a1a2e8ebe8c673b811c19df9d61739723))
* update web-dev-tooling (weekly) ([#1741](https://github.com/mbryantms/folio/issues/1741)) ([2cbb6f2](https://github.com/mbryantms/folio/commit/2cbb6f22b41cb5b953b1657e6d207c3e27e7456d))

## [0.86.0](https://github.com/mbryantms/folio/compare/v0.85.0...v0.86.0) (2026-11-19)


### Added

* **selection:** Fetch metadata and Rescan on every multi-select surface ([#1699](https://github.com/mbryantms/folio/issues/1699)) ([c1d2479](https://github.com/mbryantms/folio/commit/c1d24799e763511ed57aa0493221dbb30986a14c))
* **selection:** series admin actions, Edit metadata everywhere, Want to Read ([#1700](https://github.com/mbryantms/folio/issues/1700)) ([920be9b](https://github.com/mbryantms/folio/commit/920be9b5f53dd8a7d5ceb233afe94a47b69cc5a7))


### Fixed

* **deps:** accept chrono unmaintained advisories and bump lettre to 0.11.24 ([#1702](https://github.com/mbryantms/folio/issues/1702)) ([02e4b23](https://github.com/mbryantms/folio/commit/02e4b23f360db199a4600c2e379c97126793e77e))
* **web:** one sizing and structure standard for dropdown menus ([#1701](https://github.com/mbryantms/folio/issues/1701)) ([2e09b14](https://github.com/mbryantms/folio/commit/2e09b14507249a1bfa10a6edef0d084fae9c3adb))


### Dependencies

* lock file maintenance ([#1685](https://github.com/mbryantms/folio/issues/1685)) ([955b828](https://github.com/mbryantms/folio/commit/955b828332d6bd5dba522d531971f53787936095))
* lock file maintenance ([#1688](https://github.com/mbryantms/folio/issues/1688)) ([c95989d](https://github.com/mbryantms/folio/commit/c95989d23063aa83d391c2e2fd133e6c13eb3a56))
* lock file maintenance ([#1689](https://github.com/mbryantms/folio/issues/1689)) ([941950f](https://github.com/mbryantms/folio/commit/941950f7b980f0315be918c2a7e3aea684cf877b))
* update dependency eslint to v10.15.0 ([#1692](https://github.com/mbryantms/folio/issues/1692)) ([d99881f](https://github.com/mbryantms/folio/commit/d99881f12dd450a17a1d64254cac95b33bdf08bc))
* update dependency jsdom to v31.0.1 ([#1687](https://github.com/mbryantms/folio/issues/1687)) ([5bb2099](https://github.com/mbryantms/folio/commit/5bb2099aeb3f621ae3712370c84f2cc24a84a8e1))
* update dependency lucide-react to v1.73.0 ([#1694](https://github.com/mbryantms/folio/issues/1694)) ([97ac972](https://github.com/mbryantms/folio/commit/97ac972be5561555e2d9f3672415b7e27214a3f2))
* update dependency pnpm to v12.21.0 ([#1691](https://github.com/mbryantms/folio/issues/1691)) ([5878418](https://github.com/mbryantms/folio/commit/587841818e11f37893f83078ebad7f03fd8d1917))
* update dependency postcss@&lt;8.5.10 to v8.5.33 ([#1693](https://github.com/mbryantms/folio/issues/1693)) ([de0fb08](https://github.com/mbryantms/folio/commit/de0fb08ebf4a0fe531f14f83ee5b3ef509397414))
* update postgres:18-alpine docker digest to b6972e1 ([#1696](https://github.com/mbryantms/folio/issues/1696)) ([1b6d2f0](https://github.com/mbryantms/folio/commit/1b6d2f0d98732f46a80e4ad3da3b3557a1bd048a))
* update rust crate jsonwebtoken to v12 ([#1690](https://github.com/mbryantms/folio/issues/1690)) ([a56cb3b](https://github.com/mbryantms/folio/commit/a56cb3bce12d1fc8162fbeaafff97aa44c7742a7))
* update web-dev-tooling (weekly) ([#1684](https://github.com/mbryantms/folio/issues/1684)) ([06ed9be](https://github.com/mbryantms/folio/commit/06ed9bea80d68a31701826790774ac19d79848f2))

## [0.85.0](https://github.com/mbryantms/folio/compare/v0.84.0...v0.85.0) (2026-11-15)


### Added

* **creators:** a creator's profile is fetched from the providers ([#1682](https://github.com/mbryantms/folio/issues/1682)) ([89b19da](https://github.com/mbryantms/folio/commit/89b19dac4cba16995fc37b2d42a89d7ed0aa62c5))
* **creators:** the creator page shows the profile and library statistics ([#1683](https://github.com/mbryantms/folio/issues/1683)) ([fceec89](https://github.com/mbryantms/folio/commit/fceec89b9d14b82d44e3108a485f583334261321))
* **metadata:** a provider apply links its creators on a writeback library ([#1680](https://github.com/mbryantms/folio/issues/1680)) ([1392335](https://github.com/mbryantms/folio/commit/139233536abcdd7d6c7f9c22748e1bd86e66dfd9))

## [0.84.0](https://github.com/mbryantms/folio/compare/v0.83.0...v0.84.0) (2026-11-15)


### Added

* **covers:** cover colours come from the server, on first paint ([#1679](https://github.com/mbryantms/folio/issues/1679)) ([5509ea4](https://github.com/mbryantms/folio/commit/5509ea4294ca0b5d20bbc484ff6bad3729199c8c))
* **upcoming:** upcoming cards answer in their cover's colour ([#1677](https://github.com/mbryantms/folio/issues/1677)) ([980ddab](https://github.com/mbryantms/folio/commit/980ddabf0d5a1179cfbe65d114c3257f1abd01fe))
* **web:** a drawn Folio lockup in every title bar ([#1675](https://github.com/mbryantms/folio/issues/1675)) ([6786763](https://github.com/mbryantms/folio/commit/67867633859711508f6a5009335b05c3bcc57def))
* **web:** a view card opens from anywhere on it ([#1673](https://github.com/mbryantms/folio/issues/1673)) ([4ede97e](https://github.com/mbryantms/folio/commit/4ede97e04ffab926e71f48d30db3006f77d9618c))
* **web:** every pill on a cover follows the standard ([#1678](https://github.com/mbryantms/folio/issues/1678)) ([2fb51de](https://github.com/mbryantms/folio/commit/2fb51dee400e5d5a3ba12e5ba53874b3f5132c5a))
* **web:** one cover frame, so every cover card tilts and shines ([#1674](https://github.com/mbryantms/folio/issues/1674)) ([3a5b2e0](https://github.com/mbryantms/folio/commit/3a5b2e065c1df4bb016dd56248211529c710a1c1))
* **web:** one standard pill for cover art ([#1676](https://github.com/mbryantms/folio/issues/1676)) ([466c6ca](https://github.com/mbryantms/folio/commit/466c6ca22162f952b15fc5501a549da644d7475b))


### Fixed

* clear clippy 1.100 lints blocking the rust toolchain bump ([#1669](https://github.com/mbryantms/folio/issues/1669)) ([b34137c](https://github.com/mbryantms/folio/commit/b34137c426d7462fb29a3a6ca6355dd7d91baaec))


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.90 ([#1670](https://github.com/mbryantms/folio/issues/1670)) ([95125a4](https://github.com/mbryantms/folio/commit/95125a415641d56cd6d4cd7f618b909b79e8a8ec))
* update dependency cron-parser to v5.10.5 ([#1672](https://github.com/mbryantms/folio/issues/1672)) ([4a4518a](https://github.com/mbryantms/folio/commit/4a4518a9042ca3faea2270e667ee2b1554c1e327))
* update rust to v1.100.0 ([#1660](https://github.com/mbryantms/folio/issues/1660)) ([d3c1c70](https://github.com/mbryantms/folio/commit/d3c1c70cef1c078c6961f142fcb2e9b6cbbf987b))

## [0.83.0](https://github.com/mbryantms/folio/compare/v0.82.1...v0.83.0) (2026-11-15)


### Added

* **upcoming:** accept read-only Mylar snapshots pushed from the Mylar host ([#1662](https://github.com/mbryantms/folio/issues/1662)) ([a1414d1](https://github.com/mbryantms/folio/commit/a1414d118803f6cfc1f86afc71c03cf3cd142c20))
* **upcoming:** in-app alerts and the admin view of Mylar's activity ([#1665](https://github.com/mbryantms/folio/issues/1665)) ([47bea2a](https://github.com/mbryantms/folio/commit/47bea2adcfe378495f6a13c201bc942e796382aa))
* **upcoming:** reconcile the calendar with Mylar's snapshot and serve it to readers ([#1663](https://github.com/mbryantms/folio/issues/1663)) ([c85fee2](https://github.com/mbryantms/folio/commit/c85fee20af91c4b7efce2d12818baadc081197ef))
* **upcoming:** release calendar from Metron with an admin status page ([#1661](https://github.com/mbryantms/folio/issues/1661)) ([db6dce1](https://github.com/mbryantms/folio/commit/db6dce136822fa55dbb3f1b12f79981109a41e39))
* **upcoming:** the Upcoming page ([#1664](https://github.com/mbryantms/folio/issues/1664)) ([a0edda7](https://github.com/mbryantms/folio/commit/a0edda73b0a7551801a1ebdd1eebaa641174cad4))


### Dependencies

* update dependency @hookform/resolvers to v7.0.6 ([#1659](https://github.com/mbryantms/folio/issues/1659)) ([a35eab3](https://github.com/mbryantms/folio/commit/a35eab301ce075441ec98ef7ddfcafc0b80b96be))
* update dependency brace-expansion@&gt;=2.0.0 &lt;2.1.4 to v2.1.8 ([#1652](https://github.com/mbryantms/folio/issues/1652)) ([1b88583](https://github.com/mbryantms/folio/commit/1b885837fc4327ed997cb28248555454aca55c28))
* update dependency brace-expansion@&gt;=5.0.0 &lt;5.0.9 to v5.0.13 ([#1653](https://github.com/mbryantms/folio/issues/1653)) ([971d37c](https://github.com/mbryantms/folio/commit/971d37cb70628f7f3e8b545122de50bbd9ef0ac4))
* update dependency brace-expansion@&lt;1.1.18 to v1.1.22 ([#1654](https://github.com/mbryantms/folio/issues/1654)) ([a0ab099](https://github.com/mbryantms/folio/commit/a0ab09992c90a052797e428b548849b24f42fc2b))
* update dependency glob@&gt;=9.0.0 &lt;14.0.2 to v14.0.5 ([#1655](https://github.com/mbryantms/folio/issues/1655)) ([3bcb1f9](https://github.com/mbryantms/folio/commit/3bcb1f9c5577e5845d525dd2d7734c5fbd93b05c))
* update dependency glob@&gt;=9.0.0 &lt;14.0.2 to v14.0.6 ([#1668](https://github.com/mbryantms/folio/issues/1668)) ([45c20c2](https://github.com/mbryantms/folio/commit/45c20c22421c0be24680d5efd0200c997ced5842))
* update dependency lucide-react to v1.72.0 ([#1648](https://github.com/mbryantms/folio/issues/1648)) ([a9ca79f](https://github.com/mbryantms/folio/commit/a9ca79f18d71fcc947ceb0b61d9f844f23e2debb))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.8 ([#1650](https://github.com/mbryantms/folio/issues/1650)) ([686cb97](https://github.com/mbryantms/folio/commit/686cb976368c260b3134a117c4a3f69d46c034bb))
* update dependency next-intl to v4.15.0 ([#1649](https://github.com/mbryantms/folio/issues/1649)) ([3224aeb](https://github.com/mbryantms/folio/commit/3224aeb77f1cd56b1971760b35fbe9ccf354089b))
* update dependency next-intl to v4.15.1 ([#1667](https://github.com/mbryantms/folio/issues/1667)) ([951f0c7](https://github.com/mbryantms/folio/commit/951f0c7719b13fd397f44876730d3bca3e49958c))
* update dependency pnpm to v12.20.0 ([#1496](https://github.com/mbryantms/folio/issues/1496)) ([9ecc0b0](https://github.com/mbryantms/folio/commit/9ecc0b073d275cc6a4e8e26bc571a8b5fdec0635))
* update dependency react-hook-form to v7.92.0 ([#1651](https://github.com/mbryantms/folio/issues/1651)) ([25a30bb](https://github.com/mbryantms/folio/commit/25a30bbc9b4b910385fa44fb6c6adcce79fc3241))
* update docker/dockerfile docker tag to v1.29 ([#1658](https://github.com/mbryantms/folio/issues/1658)) ([d6e9cdd](https://github.com/mbryantms/folio/commit/d6e9cddec5cbc2b1849c3de1f17cae2b1049b784))
* update google/osv-scanner-action action to v2.7.1 ([#1646](https://github.com/mbryantms/folio/issues/1646)) ([6910c4f](https://github.com/mbryantms/folio/commit/6910c4f47a6b319cdb1ec3e97d7e5ac5d2932f69))
* update node.js to 5df7998 ([#1656](https://github.com/mbryantms/folio/issues/1656)) ([21508b8](https://github.com/mbryantms/folio/commit/21508b8d3bb28772a7f76ab473739cb6c9db543d))
* update redis:8-alpine docker digest to 7958cfb ([#1657](https://github.com/mbryantms/folio/issues/1657)) ([8c8f34f](https://github.com/mbryantms/folio/commit/8c8f34ff72cfa546de3c6d1e8e29ea76a3897577))

## [0.82.1](https://github.com/mbryantms/folio/compare/v0.82.0...v0.82.1) (2026-11-14)


### Fixed

* **cbl:** a check for updates carries on until every reading list is checked ([#1645](https://github.com/mbryantms/folio/issues/1645)) ([97a1607](https://github.com/mbryantms/folio/commit/97a16073ba620bef6b776b985fd7f42c2490d732))


### Changed

* **cbl:** a reading list is matched in one statement, not one per entry ([#1643](https://github.com/mbryantms/folio/issues/1643)) ([ed1fadb](https://github.com/mbryantms/folio/commit/ed1fadb24284d94539bb6599f4a379b176e8a6a5))


### Dependencies

* update dependency @ai-sdk/provider-utils@&lt;4.0.34 to v4.0.66 ([#1477](https://github.com/mbryantms/folio/issues/1477)) ([4d52998](https://github.com/mbryantms/folio/commit/4d529982d30c50910b1d629b7ab8b8425bddb61d))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.6 ([#1481](https://github.com/mbryantms/folio/issues/1481)) ([b9766d6](https://github.com/mbryantms/folio/commit/b9766d6ea2cae3976ab84613169b119181152830))
* update dependency minimatch@&gt;=10.0.0 &lt;11.0.1 to v11.0.7 ([#1644](https://github.com/mbryantms/folio/issues/1644)) ([041a562](https://github.com/mbryantms/folio/commit/041a5626d273904f3096f30712f2d0b54328b4ef))
* update rust crate zip to v9.5.1 ([#1498](https://github.com/mbryantms/folio/issues/1498)) ([ed7dbfc](https://github.com/mbryantms/folio/commit/ed7dbfc54d9b9e4c5b0c48e783107f1d85d27523))

## [0.82.0](https://github.com/mbryantms/folio/compare/v0.81.0...v0.82.0) (2026-11-13)


### ⚠ BREAKING CHANGES

* **ocr:** Tesseract is removed from the server, the image and the benchmark tool ([#1641](https://github.com/mbryantms/folio/issues/1641))
* **ocr:** text reading on ONNX Runtime 1.31; x86_64 hosts need AVX2 ([#1636](https://github.com/mbryantms/folio/issues/1636))

* **ocr:** Tesseract is removed from the server, the image and the benchmark tool ([#1641](https://github.com/mbryantms/folio/issues/1641)) ([ab98f62](https://github.com/mbryantms/folio/commit/ab98f629f0386dc98b8a7312f7936baa511df7a0))


### Added

* **ocr:** own Japanese recogniser; the previous detector and its switch are removed ([#1634](https://github.com/mbryantms/folio/issues/1634)) ([e4691d7](https://github.com/mbryantms/folio/commit/e4691d71e8be94828ef7e5f0b827d4a9314a1f7c))


### Fixed

* **docker:** build the server on Debian 13 so ONNX Runtime 1.31 links ([#1639](https://github.com/mbryantms/folio/issues/1639)) ([d183e52](https://github.com/mbryantms/folio/commit/d183e527fd046969f21a27a9c7100f05a45eacbb))


### Changed

* **ocr:** text reading on ONNX Runtime 1.31; x86_64 hosts need AVX2 ([#1636](https://github.com/mbryantms/folio/issues/1636)) ([f992a78](https://github.com/mbryantms/folio/commit/f992a78e2b047016b0c52b5559b6f6a4ef668b60))


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.89 ([#1640](https://github.com/mbryantms/folio/issues/1640)) ([ccc2640](https://github.com/mbryantms/folio/commit/ccc2640860eeb2b0914b2e69d170b4f9cf37b68e))
* update dependency lucide-react to v1.71.0 ([#1632](https://github.com/mbryantms/folio/issues/1632)) ([22130eb](https://github.com/mbryantms/folio/commit/22130eb869d8a5f6447acf3309a3f0c851995d8f))
* update dependency next-intl to v4.14.10 ([#1635](https://github.com/mbryantms/folio/issues/1635)) ([e642299](https://github.com/mbryantms/folio/commit/e6422995d5c2eb4caff2b44b78f8bf942c1014d8))

## [0.81.0](https://github.com/mbryantms/folio/compare/v0.80.0...v0.81.0) (2026-11-13)


### Added

* **cbl:** a reading list says when its refresh is failing and why, and a failing source is retried less often ([#1620](https://github.com/mbryantms/folio/issues/1620)) ([d3b62d0](https://github.com/mbryantms/folio/commit/d3b62d0dbab1413c18b7e65d26cca1f10291782a))
* **ocr:** text reading uses a balloon detector and a line recogniser, and outlines appear in a fraction of a second ([#1631](https://github.com/mbryantms/folio/issues/1631)) ([44b49a5](https://github.com/mbryantms/folio/commit/44b49a516c4f306f9f6e5fd4236e7abff09e0a04))


### Fixed

* **ocr:** finished text detections are kept after a timeout, a page is decoded once, and regions can be sent as percentages ([#1623](https://github.com/mbryantms/folio/issues/1623)) ([8c09194](https://github.com/mbryantms/folio/commit/8c091945546b9031d77d3425c4556ed3b8679853))
* **reader:** text capture reads the rectangle on screen, tap and panel share one set of boxes, and failures say what happened ([#1624](https://github.com/mbryantms/folio/issues/1624)) ([3b2f12d](https://github.com/mbryantms/folio/commit/3b2f12d3e22c758c509b717d2a1f9705abc600bc))
* **reconcile:** rows the confirm sweep leaves alone no longer hold back a library's removals, and the series purge counts in batches ([#1617](https://github.com/mbryantms/folio/issues/1617)) ([42315b6](https://github.com/mbryantms/folio/commit/42315b64040f834dea63f8ee0c8eeaed14148609))


### Changed

* **api:** issue cards carry the caller's reading progress, so badge-only pages skip the all-progress request ([#1621](https://github.com/mbryantms/folio/issues/1621)) ([6c9567f](https://github.com/mbryantms/folio/commit/6c9567f2c821534e32f6d47fd949871f2dade2bd))


### Dependencies

* update dependency cronstrue to v3.39.0 ([#1622](https://github.com/mbryantms/folio/issues/1622)) ([5076fa5](https://github.com/mbryantms/folio/commit/5076fa5ef9c731dfe15e06da47ee9056f95536e1))
* update dependency next to v16.4.6 ([#1627](https://github.com/mbryantms/folio/issues/1627)) ([bffd9db](https://github.com/mbryantms/folio/commit/bffd9dba276a53425be180aa0f75fb20bcca6533))
* update nextjs monorepo to v16.4.6 ([#1626](https://github.com/mbryantms/folio/issues/1626)) ([118ba2a](https://github.com/mbryantms/folio/commit/118ba2a35b1e6341d3a919b3483fbb58b0aac1fa))
* update rust crate arc-swap to v1.9.5 ([#1625](https://github.com/mbryantms/folio/issues/1625)) ([935886b](https://github.com/mbryantms/folio/commit/935886b84f83d0ea7b32d19fb87ddcf04c1a0240))


### Build & CI

* **docker:** the OCR sources and language data are fetched by pinned digest before the image is built ([#1619](https://github.com/mbryantms/folio/issues/1619)) ([cfac5c0](https://github.com/mbryantms/folio/commit/cfac5c05799233315626b246c4cc460fb891951e))

## [0.80.0](https://github.com/mbryantms/folio/compare/v0.79.0...v0.80.0) (2026-11-12)


### ⚠ BREAKING CHANGES

* **acl:** a series is rated by its highest-rated issue, and its issues follow it ([#1602](https://github.com/mbryantms/folio/issues/1602))
* **api:** Non-admin API responses no longer include file paths, library root paths or library settings. Clients that need them must use an admin account.

### Added

* **admin:** scan rows show their exact finding count, and safety refusals are worded as such ([#1588](https://github.com/mbryantms/folio/issues/1588)) ([657f6d4](https://github.com/mbryantms/folio/commit/657f6d496a2adff7f522eed201c9e705384b8f13))
* **admin:** the age-cap control groups ratings, can hide unrated series and shows what it hides ([#1607](https://github.com/mbryantms/folio/issues/1607)) ([33bcd43](https://github.com/mbryantms/folio/commit/33bcd43c0915e4a5da254c36e46b3465090f5020))
* **rate-limit:** page and thumbnail requests have a per-user limit ([#1603](https://github.com/mbryantms/folio/issues/1603)) ([8d69ce0](https://github.com/mbryantms/folio/commit/8d69ce0ce9481e8f288ea710e34430042d7703a8))
* **scanner:** warn when one scan removes an unusually large share of a library ([#1594](https://github.com/mbryantms/folio/issues/1594)) ([489c03e](https://github.com/mbryantms/folio/commit/489c03ea368c93cc603f227ff465462b17fa34c0))
* **search:** suggest close series names when a search finds nothing ([#1589](https://github.com/mbryantms/folio/issues/1589)) ([2ed3453](https://github.com/mbryantms/folio/commit/2ed3453f40d32e6e3834e6b8890c5c9c394a2151))
* **view-groups:** reading list groups nest up to four levels, by drag and drop or by menu ([#1616](https://github.com/mbryantms/folio/issues/1616)) ([36cd714](https://github.com/mbryantms/folio/commit/36cd714bf0d8e5de3a6490e42069ce1ab399a69c))
* **web:** reading lists are a tree table with full names, folder totals and sorting inside folders ([#1612](https://github.com/mbryantms/folio/issues/1612)) ([d86bcb0](https://github.com/mbryantms/folio/commit/d86bcb07e2754ad08078059f33b96d99fa8113b2))


### Fixed

* **acl:** a series is rated by its highest-rated issue, and its issues follow it ([#1602](https://github.com/mbryantms/folio/issues/1602)) ([7e9b9d6](https://github.com/mbryantms/folio/commit/7e9b9d682d5eb07b6170aca40fe161dee17515c9))
* **acl:** age-rating filters fold spellings, and a rating declared in series.json is read in its common forms ([#1611](https://github.com/mbryantms/folio/issues/1611)) ([d499018](https://github.com/mbryantms/folio/commit/d4990184ee367e9743abad409110c1f01f43b508))
* **api:** an object the caller cannot see answers like one that does not exist ([#1583](https://github.com/mbryantms/folio/issues/1583)) ([c1c477e](https://github.com/mbryantms/folio/commit/c1c477e4d6941e49b13b267174e6321a7443263d))
* **api:** readers no longer receive server paths or library settings ([#1581](https://github.com/mbryantms/folio/issues/1581)) ([63389a7](https://github.com/mbryantms/folio/commit/63389a76ead2cc491c194c604102477d0778d1fd))
* **archive:** a retried rewrite keeps the original's backup, restore keeps the file it replaces, and a restore finishes whatever the request does ([#1613](https://github.com/mbryantms/folio/issues/1613)) ([eb7d98a](https://github.com/mbryantms/folio/commit/eb7d98af14782a650355ff3bc3ca4f539ef0c1eb))
* **archive:** only backups Folio wrote are pruned, and a backup's age counts from when it was made ([#1608](https://github.com/mbryantms/folio/issues/1608)) ([19ca373](https://github.com/mbryantms/folio/commit/19ca373b036c72730c5be9c48c42e6fdbeaa2bcb))
* **auth:** a refresh whose response was lost can be retried for a minute ([#1606](https://github.com/mbryantms/folio/issues/1606)) ([7e0ae39](https://github.com/mbryantms/folio/commit/7e0ae39572f9628e0035ed3bb6844c6ecb7a4a89))
* **ocr:** model downloads are pinned to a revision and verified by digest ([#1582](https://github.com/mbryantms/folio/issues/1582)) ([f3df56f](https://github.com/mbryantms/folio/commit/f3df56fa9785ec5057129db6b1d8f583a4ee28ca))
* **pages:** missing, malformed and changed archives answer honestly, and OCR is capped ([#1593](https://github.com/mbryantms/folio/issues/1593)) ([5630a1d](https://github.com/mbryantms/folio/commit/5630a1d973fa7a9c01710d7572825d1909fe544c))
* **purge:** rows that cannot be checked no longer hold back the rest of a library's purge ([#1614](https://github.com/mbryantms/folio/issues/1614)) ([c1f1330](https://github.com/mbryantms/folio/commit/c1f133094a386db414f9dfa8b5ae5a9a1d205773))
* **scanner:** a cancelled or failed full scan no longer marks findings as resolved ([#1601](https://github.com/mbryantms/folio/issues/1601)) ([69ae210](https://github.com/mbryantms/folio/commit/69ae2102ca862544973bae5450763a7373749bf4))
* **scanner:** a folder's files are ingested in natural order, and the second page read needs no permit ([#1610](https://github.com/mbryantms/folio/issues/1610)) ([61540ef](https://github.com/mbryantms/folio/commit/61540ef636a529b730b6940662f42e6679992ef4))
* **web:** starting a metadata search for a series shows one notice, not two ([#1604](https://github.com/mbryantms/folio/issues/1604)) ([c169a01](https://github.com/mbryantms/folio/commit/c169a016c28d7186eaf42cc6a538b52caedac498))


### Changed

* **entities:** entity, creator and people lists cost the page, not the library ([#1591](https://github.com/mbryantms/folio/issues/1591)) ([836edf4](https://github.com/mbryantms/folio/commit/836edf4774fd7a7b5a8d56956eeaea27fa754ec6))
* **scanner:** hash pages in the prepare phase, outside the batch transaction ([#1596](https://github.com/mbryantms/folio/issues/1596)) ([f3e6903](https://github.com/mbryantms/folio/commit/f3e6903dd6dfa0b1ffd61c5e724a16cd37a2b9bf))
* **web:** the reader's first load sheds the queries barrel and two root-layout helpers ([#1609](https://github.com/mbryantms/folio/issues/1609)) ([43743b3](https://github.com/mbryantms/folio/commit/43743b3c9b3939ae2e8c36044f16749828912e4a))


### Dependencies

* update alpine:3 docker digest to f59abe6 ([#1597](https://github.com/mbryantms/folio/issues/1597)) ([5af06ab](https://github.com/mbryantms/folio/commit/5af06abe2d4d6b01a48d8dfada663d8647b03ee8))
* update dependency @hookform/resolvers to v7.0.5 ([#1500](https://github.com/mbryantms/folio/issues/1500)) ([449f7c7](https://github.com/mbryantms/folio/commit/449f7c75d7061c2606bf89d5bcfe213484f2fb80))
* update dependency metron-tagger to v5.2.0 ([#1600](https://github.com/mbryantms/folio/issues/1600)) ([0125478](https://github.com/mbryantms/folio/commit/0125478bc934a72ecfa2c88d766970349daca045))
* update dependency oasdiff/oasdiff to v1.37.0 ([#1605](https://github.com/mbryantms/folio/issues/1605)) ([dd3b8be](https://github.com/mbryantms/folio/commit/dd3b8be3431eaf0ccd53d2c011975233220bdc53))


### Build & CI

* apt has three fallback mirrors, not one ([#1599](https://github.com/mbryantms/folio/issues/1599)) ([39150f3](https://github.com/mbryantms/folio/commit/39150f3e47a891d5a034b7741bdf6f3da1e003c2))
* apt retries a failed download instead of failing the job ([#1595](https://github.com/mbryantms/folio/issues/1595)) ([efc11d9](https://github.com/mbryantms/folio/commit/efc11d977a126370fe9400a4dc272d9953624bab))

## [0.79.0](https://github.com/mbryantms/folio/compare/v0.78.0...v0.79.0) (2026-11-11)


### ⚠ BREAKING CHANGES

* **library:** multi-part RAR comics are no longer read. Repack them as a single archive.

### Added

* **web:** series cards show read state, and the collection badge says what it means ([#1577](https://github.com/mbryantms/folio/issues/1577)) ([807558b](https://github.com/mbryantms/folio/commit/807558b74d32efa12eba41c29db1a1a8f57efc84))


### Fixed

* **library:** archives are read and written through checked handles, never by name ([#1576](https://github.com/mbryantms/folio/issues/1576)) ([cd76e7e](https://github.com/mbryantms/folio/commit/cd76e7e22a49885fa5ae266bd0949e586af5025b))


### Changed

* **web:** the home page's first rail arrives with the page ([#1580](https://github.com/mbryantms/folio/issues/1580)) ([cb49c13](https://github.com/mbryantms/folio/commit/cb49c137dbd81776cba689e4378edb299765f2f9))


### Build & CI

* **perf:** weekly query-plan gate ([#1578](https://github.com/mbryantms/folio/issues/1578)) ([d00c504](https://github.com/mbryantms/folio/commit/d00c5041c5298e91a1458d1e2576318356acbc2e))

## [0.78.0](https://github.com/mbryantms/folio/compare/v0.77.3...v0.78.0) (2026-11-11)


### ⚠ BREAKING CHANGES

* **library:** a library organised with symlinked folders stops indexing what is behind them. Those series are reported as health findings and soft-removed; place the real folder or a bind mount at the same path to restore them.
* **oidc:** with auth.oidc.link_local_by_verified_email on, a linked account can no longer sign in with its old local password. Keep a separate local admin account as a fallback for when the provider is unavailable.
* **auth:** app passwords are refused with 403 outside the reader routes. Scripts that called /api or /auth with an app password must sign in with a session instead.

### Added

* **rails:** new in series you are reading ([#1570](https://github.com/mbryantms/folio/issues/1570)) ([e17cbb1](https://github.com/mbryantms/folio/commit/e17cbb153c23599ea068ffdc22f056587faf307c))
* **web:** first-run setup card when no library exists ([#1524](https://github.com/mbryantms/folio/issues/1524)) ([857fe0c](https://github.com/mbryantms/folio/commit/857fe0cef821643f299460fec2f87b2382ccad85))
* **web:** one cover size for every grid and rail ([#1575](https://github.com/mbryantms/folio/issues/1575)) ([ce8fa44](https://github.com/mbryantms/folio/commit/ce8fa44285938ff958e2f7dd71ecadbc7ec09e79))
* **web:** reading lists in the sidebar ([#1554](https://github.com/mbryantms/folio/issues/1554)) ([0cd289f](https://github.com/mbryantms/folio/commit/0cd289fa44fe1091d14a5ad1a9d6f786c3edc457))


### Fixed

* **account:** email changes need the current password and confirmation ([#1544](https://github.com/mbryantms/folio/issues/1544)) ([5a1d2f6](https://github.com/mbryantms/folio/commit/5a1d2f641d0fa4402b07707ebfc2dbed09eae727))
* **acl:** entity pages and counts follow the issue-level age cap ([#1569](https://github.com/mbryantms/folio/issues/1569)) ([f64a324](https://github.com/mbryantms/folio/commit/f64a3247fda462a5e3ce5df25f9ffcdca6ada267))
* **acl:** the issue-level age cap applies inside a visible series ([#1556](https://github.com/mbryantms/folio/issues/1556)) ([b0523b2](https://github.com/mbryantms/folio/commit/b0523b2dabb4b225cdbe256d4b51e2118b43b178))
* **admin:** tablet layout, neutral status tones and findings on scan rows ([#1545](https://github.com/mbryantms/folio/issues/1545)) ([66ba21c](https://github.com/mbryantms/folio/commit/66ba21c2a8cc64d3ac8e24500fb9d199231d92b2))
* **api:** bound CSP report size and log only selected fields ([#1515](https://github.com/mbryantms/folio/issues/1515)) ([63352f7](https://github.com/mbryantms/folio/commit/63352f70f017e71a8eda57448ec5203b06936866))
* **api:** spreadsheet-safe exports, safe download names and bounded list bodies ([#1565](https://github.com/mbryantms/folio/issues/1565)) ([9492ac1](https://github.com/mbryantms/folio/commit/9492ac1bbb25da9c6787ad60e10947218d073724))
* **archive-rewrite:** boot cleanup removes only its own staging files ([#1537](https://github.com/mbryantms/folio/issues/1537)) ([b9d8a1f](https://github.com/mbryantms/folio/commit/b9d8a1f129252f3ea6f966a4a2614cd347314b38))
* **audit:** library creation and admin edits to shared lists are audited ([#1553](https://github.com/mbryantms/folio/issues/1553)) ([aac984f](https://github.com/mbryantms/folio/commit/aac984f0a92dd014b2546fe67597eced9285e3cf))
* **auth:** app passwords are looked up by digest, with lockout and bounded hashing ([#1564](https://github.com/mbryantms/folio/issues/1564)) ([abe747b](https://github.com/mbryantms/folio/commit/abe747bad8b0696c25b18264280c1f7e98a44c70))
* **auth:** atomic refresh rotation, a session age limit, 1-hour access tokens and proactive refresh ([#1571](https://github.com/mbryantms/folio/issues/1571)) ([266c92a](https://github.com/mbryantms/folio/commit/266c92a2847128be4087792004f6f73a16436433))
* **auth:** scope app passwords to reader clients ([#1516](https://github.com/mbryantms/folio/issues/1516)) ([1c51a48](https://github.com/mbryantms/folio/commit/1c51a4860c341a53e1483a7798cfebdf658c4048))
* **auth:** sign-in checks the password first, refuses cross-site posts and bounds hashing ([#1568](https://github.com/mbryantms/folio/issues/1568)) ([dfc1542](https://github.com/mbryantms/folio/commit/dfc1542716bcc71d7380a913131e7c0fe8a9f64f))
* **cbl:** list entries respect the reader's library access ([#1536](https://github.com/mbryantms/folio/issues/1536)) ([26e5094](https://github.com/mbryantms/folio/commit/26e50949e9ea708acc68bd6281273597c158fcb4))
* **cbl:** refreshes use the vetted client, with deadlines, atomic writes and the entry cap ([#1567](https://github.com/mbryantms/folio/issues/1567)) ([873d145](https://github.com/mbryantms/folio/commit/873d145d320c7f7962d8e989b2169ab4921748b6))
* **config:** local sign-in is the default when no single sign-on is configured ([#1549](https://github.com/mbryantms/folio/issues/1549)) ([fa700f4](https://github.com/mbryantms/folio/commit/fa700f4744bf3c4b633bb5a70247785dd0d048ec))
* **csrf:** app-password exemption applies only on reader routes ([#1538](https://github.com/mbryantms/folio/issues/1538)) ([ed5d901](https://github.com/mbryantms/folio/commit/ed5d9019919b77bcf8702d02035bac7212b11f7b))
* **email:** a skipped mail is logged without its body ([#1542](https://github.com/mbryantms/folio/issues/1542)) ([041667e](https://github.com/mbryantms/folio/commit/041667edcd2cf183083e9af12386a2445e6c2621))
* **http:** access-checked covers are cached privately ([#1530](https://github.com/mbryantms/folio/issues/1530)) ([5392229](https://github.com/mbryantms/folio/commit/5392229ccae9a0f34bb5238cc0efbff66ad7d6c7))
* **jobs:** orphan sweep queries live issues in batches ([#1529](https://github.com/mbryantms/folio/issues/1529)) ([48d85dd](https://github.com/mbryantms/folio/commit/48d85dd19c6ea7721b008bc4c7268eb5d1c60c2b))
* **jobs:** the scan coalescing key is claimed atomically, kept alive and released only by its holder ([#1574](https://github.com/mbryantms/folio/issues/1574)) ([639b809](https://github.com/mbryantms/folio/commit/639b8094b7a43a7911b42503177d43f6a02bc449))
* **library:** symlinks are never followed, by the scanner or when serving ([#1560](https://github.com/mbryantms/folio/issues/1560)) ([55292b4](https://github.com/mbryantms/folio/commit/55292b450c35926476f7e84bb0be6659cc9286ad))
* **metadata:** locations from files get entity rows ([#1540](https://github.com/mbryantms/folio/issues/1540)) ([e2967ca](https://github.com/mbryantms/folio/commit/e2967ca2ea84167e308103977c8ba88d2415b776))
* **oidc:** an auto-linked account becomes single-sign-on only ([#1557](https://github.com/mbryantms/folio/issues/1557)) ([573b1b0](https://github.com/mbryantms/folio/commit/573b1b0d6163172aac245f8914a47543785204b4))
* **opds:** per-series feeds omit removed issues and removed series ([#1539](https://github.com/mbryantms/folio/issues/1539)) ([6d4103a](https://github.com/mbryantms/folio/commit/6d4103abd99ceab50ede5bbde33ed63a4e373eae))
* **proxy:** forwarded headers come from the server, not the client ([#1543](https://github.com/mbryantms/folio/issues/1543)) ([a62da15](https://github.com/mbryantms/folio/commit/a62da159a06547eb18b3a725851e200f4e9fdee3))
* **rails:** the see-all pages paginate instead of stopping at 24 ([#1566](https://github.com/mbryantms/folio/issues/1566)) ([63bc9d3](https://github.com/mbryantms/folio/commit/63bc9d37de8a90bc4ed796f31aabd96ab2e658b1))
* **reader:** exit returns to where reading started ([#1546](https://github.com/mbryantms/folio/issues/1546)) ([371817d](https://github.com/mbryantms/folio/commit/371817d986c4128e2b012c1d4726997901d91556))
* **reader:** Screen fit by default on wide windows ([#1547](https://github.com/mbryantms/folio/issues/1547)) ([99d3f7e](https://github.com/mbryantms/folio/commit/99d3f7e7870f230450dc17cf4d75a77f2f69f296))
* **reconcile:** confirm and purge only what is really gone ([#1550](https://github.com/mbryantms/folio/issues/1550)) ([ad423a2](https://github.com/mbryantms/folio/commit/ad423a2ff1dea1235c398fdb6b529757e81b25d9))
* **scanner:** a returning folder restores its issues and its series ([#1534](https://github.com/mbryantms/folio/issues/1534)) ([e8cb3ed](https://github.com/mbryantms/folio/commit/e8cb3edb537660c18f1a17a4f7c34c174ef69510))
* **views:** bounded filters and time-boxed filter queries ([#1548](https://github.com/mbryantms/folio/issues/1548)) ([be0913d](https://github.com/mbryantms/folio/commit/be0913de3e1d94e72a546363d35f8e2a6ad1daa1))
* **web:** capped see-all pages say they show the most recent items ([#1533](https://github.com/mbryantms/folio/issues/1533)) ([f855288](https://github.com/mbryantms/folio/commit/f8552884fcc143ff030de2c7081785cd0ea90155))
* **web:** confirmation dialogs replace window.confirm, and the milestone dialog traps focus ([#1551](https://github.com/mbryantms/folio/issues/1551)) ([44a6e1f](https://github.com/mbryantms/folio/commit/44a6e1f491b1d76c9c203e581cf6877c09e5e6e7))
* **web:** failed page fetches stop looping and failed panels offer a retry ([#1527](https://github.com/mbryantms/folio/issues/1527)) ([3a55fda](https://github.com/mbryantms/folio/commit/3a55fda3da81b51568c473c678ac906e3e18e3c5))
* **web:** header search popover closes when focus leaves it ([#1523](https://github.com/mbryantms/folio/issues/1523)) ([e8d9e09](https://github.com/mbryantms/folio/commit/e8d9e0970053f105466d7f24e719333bf25cd749))
* **web:** issue list shows an error with retry instead of an empty state ([#1518](https://github.com/mbryantms/folio/issues/1518)) ([1e2a941](https://github.com/mbryantms/folio/commit/1e2a941b3cb014981e43cc90e93e258aacfd5cbf))
* **web:** long-press sheet ignores the gesture that opened it ([#1519](https://github.com/mbryantms/folio/issues/1519)) ([f444c2b](https://github.com/mbryantms/folio/commit/f444c2b0ffb67a1ad55b243c49c93bbf3b727469))
* **web:** one issue-label helper so untitled issues are not numbered twice ([#1531](https://github.com/mbryantms/folio/issues/1531)) ([02bffd6](https://github.com/mbryantms/folio/commit/02bffd6243cc9cb36c6202aa2f25c26b187de8db))
* **web:** progress sync retries while online and says what it is doing ([#1526](https://github.com/mbryantms/folio/issues/1526)) ([bf2b98c](https://github.com/mbryantms/folio/commit/bf2b98c92e1284ab12907cc7826a5347778482eb))
* **web:** provider hints and profile fetches are for admins only ([#1555](https://github.com/mbryantms/folio/issues/1555)) ([74a1c64](https://github.com/mbryantms/folio/commit/74a1c6475dc6b68ab17948b5f40600a90005216e))
* **web:** reader header, card action and rating stars get the standard touch target ([#1562](https://github.com/mbryantms/folio/issues/1562)) ([120f609](https://github.com/mbryantms/folio/commit/120f609c1e185fca3700907e498b4a950e5eccdf))
* **web:** series statistics refresh after a progress change ([#1532](https://github.com/mbryantms/folio/issues/1532)) ([7608354](https://github.com/mbryantms/folio/commit/760835415b6e09fc5a06c17a2d44e27d3c44442b))
* **ws:** cookie-authenticated upgrades must come from the app's own origin ([#1541](https://github.com/mbryantms/folio/issues/1541)) ([149d7b4](https://github.com/mbryantms/folio/commit/149d7b4d35885a4043ea9680e901ed7716aac5b3))


### Changed

* **reader:** drag-turn and other deferred code load after the first page ([#1563](https://github.com/mbryantms/folio/issues/1563)) ([57f2895](https://github.com/mbryantms/folio/commit/57f289577857f0f07df1024ef2cd65b1ea64fb56))
* **reading:** a progress write hashes the page only when the hash is stored ([#1573](https://github.com/mbryantms/folio/issues/1573)) ([2be994f](https://github.com/mbryantms/folio/commit/2be994f48d1cbd936d219ddbbd3d6162a279675f))
* **server:** accepted and upstream connections disable Nagle's algorithm ([#1572](https://github.com/mbryantms/folio/issues/1572)) ([9e27960](https://github.com/mbryantms/folio/commit/9e27960aeb7dabb9a04112bf0025dcdec04524ec))

## [0.77.3](https://github.com/mbryantms/folio/compare/v0.77.2...v0.77.3) (2026-11-09)


### Fixed

* **ci:** accept RUSTSEC-2026-0459 until sqlx-sqlite allows libsqlite3-sys 0.39 ([#1513](https://github.com/mbryantms/folio/issues/1513)) ([6e626c9](https://github.com/mbryantms/folio/commit/6e626c975b7eb5e3470d62085962b26884861fcb))
* **web:** the reader's cover no longer hides a failed or turning page, and Tap to retry works ([#1510](https://github.com/mbryantms/folio/issues/1510)) ([8a5abb7](https://github.com/mbryantms/folio/commit/8a5abb7e14a7256d1a48ad5ea7a86d006b5ed3f6))


### Dependencies

* lock file maintenance ([#1508](https://github.com/mbryantms/folio/issues/1508)) ([e89d255](https://github.com/mbryantms/folio/commit/e89d25577b011f1e97c5eccee56e0403caa0cf24))
* move the OIDC test's RSA key to rsa 0.10 ([#1512](https://github.com/mbryantms/folio/issues/1512)) ([4b636cb](https://github.com/mbryantms/folio/commit/4b636cb86982a2cf395d6279b2e16fa71151351e))

## [0.77.2](https://github.com/mbryantms/folio/compare/v0.77.1...v0.77.2) (2026-11-09)


### Fixed

* **web:** stop the Back flight's cover sticking over the reader ([#1505](https://github.com/mbryantms/folio/issues/1505)) ([90a7821](https://github.com/mbryantms/folio/commit/90a782199570cfab162c07f6e3c840d3c7a9f189))


### Dependencies

* lock file maintenance ([#1506](https://github.com/mbryantms/folio/issues/1506)) ([f2aff62](https://github.com/mbryantms/folio/commit/f2aff62b0b6d4fef1a2792b7fd404d133fe64f78))

## [0.77.1](https://github.com/mbryantms/folio/compare/v0.77.0...v0.77.1) (2026-11-08)


### Dependencies

* run TypeScript 7 side by side with the TS 6 API ([#1502](https://github.com/mbryantms/folio/issues/1502)) ([1420433](https://github.com/mbryantms/folio/commit/142043361a860afa4320f7f1d25fa589f602edd5))
* take the open majors: resolvers 7, jsdom 31, sevenz-rust2 0.25, Node 26 runtime, Ubuntu 26.04 runners ([#1491](https://github.com/mbryantms/folio/issues/1491)) ([0a95d95](https://github.com/mbryantms/folio/commit/0a95d955292c616ebdca7350dc8552e5be51f9f1))
* update dependency @scalar/api-reference-react to v0.9.88 ([#1478](https://github.com/mbryantms/folio/issues/1478)) ([0c886b9](https://github.com/mbryantms/folio/commit/0c886b9b706a6936edb863a19eb8601c2e8404f2))
* update dependency cron-parser to v5.10.3 ([#1480](https://github.com/mbryantms/folio/issues/1480)) ([e0cf943](https://github.com/mbryantms/folio/commit/e0cf94342a05cb05031e9d2986d271a29b1c4664))
* update dependency eslint to v10.14.0 ([#1490](https://github.com/mbryantms/folio/issues/1490)) ([e8dfac2](https://github.com/mbryantms/folio/commit/e8dfac28eae08ba516cccff860c845a62ae9139d))
* update dependency lucide-react to v1.69.0 ([#1495](https://github.com/mbryantms/folio/issues/1495)) ([ed939d7](https://github.com/mbryantms/folio/commit/ed939d70d94e69806df4efd269019e191fd7c82e))
* update everything to latest and clear the Cargo findings in the dependency-health issue ([#1479](https://github.com/mbryantms/folio/issues/1479)) ([2ea8a8b](https://github.com/mbryantms/folio/commit/2ea8a8b1eeb7baa86a7e27c39d3ef07a49d0fadb))
* update nextjs monorepo to v16.4.5 ([#1484](https://github.com/mbryantms/folio/issues/1484)) ([bba9b2a](https://github.com/mbryantms/folio/commit/bba9b2a2a713da813bccc8e5e16f2ec1d9e5f07e))
* update nextjs monorepo to v16.4.5 ([#1485](https://github.com/mbryantms/folio/issues/1485)) ([7fedc71](https://github.com/mbryantms/folio/commit/7fedc71dfd3fa9ccfd69fde40623f72d92291db8))
* update node.js to add5c17 ([#1475](https://github.com/mbryantms/folio/issues/1475)) ([8b2117c](https://github.com/mbryantms/folio/commit/8b2117cdf213686975510d306128daa0e94447ee))
* update sigstore/cosign-installer action to v4.1.3 ([#1488](https://github.com/mbryantms/folio/issues/1488)) ([8e9598c](https://github.com/mbryantms/folio/commit/8e9598c47584f52d024959f5837117e4462dd46c))
* update softprops/action-gh-release digest to 8a0cd65 ([#1494](https://github.com/mbryantms/folio/issues/1494)) ([0cde3a2](https://github.com/mbryantms/folio/commit/0cde3a2eca36a5b5e2ac63d9551d0a0176c15edc))


### Build & CI

* alert when the self-hosted Renovate runner goes silent ([#1492](https://github.com/mbryantms/folio/issues/1492)) ([c2f0943](https://github.com/mbryantms/folio/commit/c2f094343b36e7d62388e5f9c2d2fe13a84549a0))

## [0.77.0](https://github.com/mbryantms/folio/compare/v0.76.0...v0.77.0) (2026-11-06)


### Added

* **admin:** one place to watch scans; merge overlapping activity pages ([#1471](https://github.com/mbryantms/folio/issues/1471)) ([075c444](https://github.com/mbryantms/folio/commit/075c4447bd11a655bec09c490506ec0d87e7343c))


### Fixed

* **web:** cover grids render at the slider width; centre the resting cover stack ([#1473](https://github.com/mbryantms/folio/issues/1473)) ([a90490a](https://github.com/mbryantms/folio/commit/a90490a34106d1eba6d52b80f43e759f4199e0dc))

## [0.76.0](https://github.com/mbryantms/folio/compare/v0.75.0...v0.76.0) (2026-11-05)


### Added

* **web:** in-app Back on series and issue pages, with the cover flying back into its card ([2e14ed8](https://github.com/mbryantms/folio/commit/2e14ed8326c7524811e13e84a81037cf37f33582))
* **web:** loading skeletons match the reader's card size on every grid and rail ([8ccc24b](https://github.com/mbryantms/folio/commit/8ccc24baa479987a7b9ba6d34d7f3b0e5ffd3a35))
* **web:** Settings → Privacy replaces Reading History & Privacy ([8ccc24b](https://github.com/mbryantms/folio/commit/8ccc24baa479987a7b9ba6d34d7f3b0e5ffd3a35))


### Fixed

* **web:** even spacing above the Effects section on Settings → Theme ([8ccc24b](https://github.com/mbryantms/folio/commit/8ccc24baa479987a7b9ba6d34d7f3b0e5ffd3a35))
* **web:** series page on phones matches the issue page (full-width cover, tabs above the issue list) ([2e14ed8](https://github.com/mbryantms/folio/commit/2e14ed8326c7524811e13e84a81037cf37f33582))

## [0.75.0](https://github.com/mbryantms/folio/compare/v0.74.0...v0.75.0) (2026-11-05)


### Added

* Folio Flair 1.0 — motion, optional effects, reading log and live admin ([#1466](https://github.com/mbryantms/folio/issues/1466)) ([73a1671](https://github.com/mbryantms/folio/commit/73a16714f61213a19f340b8a44992f6bd46bac78))

### Highlights

- **Effects** (Settings → Theme → Effects): per-account switches for cover
  tilt and sheen, tinted hero backdrops, page scrub on hover, series
  thickness, creator/character hover previews, and in the reader ambient
  page glow and page curl. Standard motion is on by default; the heavier
  effects are opt-in and respect reduced motion.
- **Motion**: covers morph from cards into detail pages and into the reader;
  route cross-fades, sliding tab underlines and segmented thumbs, count-up
  stats, gliding progress, swipe-to-dismiss sheets, branded pull-to-refresh.
- **Reader**: momentum drag-to-turn, a page scrubber with previews, a
  magnifying page strip, and a finishing moment with series, reading-list
  and collection progress.
- **Reading log**: an Overview with Finished, Stats and Sessions tabs, and a
  Year in review story.
- **Collections and views**: drag-to-arrange boards; Undo replaces confirm
  dialogs for recoverable removals; mark read/unread is instant and undoable.
- **Admin**: a live scan panel on the Scan dashboard and Queued → Running →
  Done queue lanes.
- **Loading states**: every page's skeleton now matches the page it stands
  in for.
- **Fixed**: background workers survive a quick server restart (scans no
  longer sit "Queued"); clearing the queue keeps the live workers.

Upgrade: one additive migration (per-user effect preferences).

## [0.74.0](https://github.com/mbryantms/folio/compare/v0.73.0...v0.74.0) (2026-11-03)


### Added

* first-run guided tour with starter reading lists ([#1464](https://github.com/mbryantms/folio/issues/1464)) ([a08c043](https://github.com/mbryantms/folio/commit/a08c043aba11d56fca062f25d6beb284c3ae5c74))
* per-library sidebar defaults + admin-shared reading lists ([#1462](https://github.com/mbryantms/folio/issues/1462)) ([e02c141](https://github.com/mbryantms/folio/commit/e02c141329e1f8ebd076528eff14eb057bb6c99c))
* user-selectable cover stacks on reading-list and collection cards ([#1463](https://github.com/mbryantms/folio/issues/1463)) ([e643f78](https://github.com/mbryantms/folio/commit/e643f780d5ca379ce4b975c1efa12cc7f7a3b31d))

## [0.73.0](https://github.com/mbryantms/folio/compare/v0.72.2...v0.73.0) (2026-11-02)


### Added

* **auth:** optional grant-all-libraries for new OIDC accounts ([#1460](https://github.com/mbryantms/folio/issues/1460)) ([80da342](https://github.com/mbryantms/folio/commit/80da3426f9b82097e7cbe07939340ef4d1a131dc))

## [0.72.2](https://github.com/mbryantms/folio/compare/v0.72.1...v0.72.2) (2026-11-02)


### Fixed

* **pwa:** a stuck service worker can no longer trap the app offline ([#1457](https://github.com/mbryantms/folio/issues/1457)) ([ae1f3cd](https://github.com/mbryantms/folio/commit/ae1f3cd079bae6d9e75c636f6332a616e6038949))
* **web:** sidebar footer stays on screen in the installed iPad app ([#1459](https://github.com/mbryantms/folio/issues/1459)) ([d4aebc3](https://github.com/mbryantms/folio/commit/d4aebc3232877939e3b3a68d0c525e12b5429229))

## [0.72.1](https://github.com/mbryantms/folio/compare/v0.72.0...v0.72.1) (2026-11-02)


### Fixed

* **auth:** sign-out ends the IdP session and leaves the tab once ([#1454](https://github.com/mbryantms/folio/issues/1454)) ([5918d69](https://github.com/mbryantms/folio/commit/5918d69eaf864e7fffd00f12f0085a4bdd05226d))
* **deps:** pin minimatch 11 and glob 14 past the two moderate advisories ([#1452](https://github.com/mbryantms/folio/issues/1452)) ([8e3e0f9](https://github.com/mbryantms/folio/commit/8e3e0f90179cb2ae915052e2555880e98a8db2c0))
* **dev:** track the Dex dev config; correct the ?local=1 break-glass docs ([#1455](https://github.com/mbryantms/folio/issues/1455)) ([5459342](https://github.com/mbryantms/folio/commit/5459342e8990b4b8c49f6433a850b049bfc16d55))
* **web:** no /auth/me probe on the sign-in pages ([#1456](https://github.com/mbryantms/folio/issues/1456)) ([179abaf](https://github.com/mbryantms/folio/commit/179abaf8cf6f93c3628f2cef4ba926f2fb5c848a))

## [0.72.0](https://github.com/mbryantms/folio/compare/v0.71.0...v0.72.0) (2026-11-01)


### Added

* **auth:** optional OIDC auto-redirect from /sign-in ([#1451](https://github.com/mbryantms/folio/issues/1451)) ([8adbd2d](https://github.com/mbryantms/folio/commit/8adbd2d8bd96b7db6566fc5a3855494b1a8f7d47))


### Fixed

* **jobs:** orphan sweep reclaims confirmed removals ([#1449](https://github.com/mbryantms/folio/issues/1449)) ([91eba90](https://github.com/mbryantms/folio/commit/91eba901a732e9a193415ba62ac4348c8b36cb55))
* **web:** dark-theme red clears WCAG AA; drop the axe destructive exclusions ([#1448](https://github.com/mbryantms/folio/issues/1448)) ([0e31433](https://github.com/mbryantms/folio/commit/0e314339e425ecc42715844a648baed6d276f6ac))

## [0.71.0](https://github.com/mbryantms/folio/compare/v0.70.0...v0.71.0) (2026-11-01)


### Added

* **account:** delete your own account ([#1431](https://github.com/mbryantms/folio/issues/1431)) ([c7a8194](https://github.com/mbryantms/folio/commit/c7a81942ebea6611ee75b2a09b8d18b46c4fbd5c))
* **admin:** audit log retention with export-and-trim ([#1406](https://github.com/mbryantms/folio/issues/1406)) ([a9b7107](https://github.com/mbryantms/folio/commit/a9b71070062a5e16e205143464b8fafef027d31d))
* **admin:** bulk re-emit sidecars for a library ([#1433](https://github.com/mbryantms/folio/issues/1433)) ([485543e](https://github.com/mbryantms/folio/commit/485543ea4abb9a255e066194081d19679adef1f9))
* **admin:** per-library counts and disk usage ([#1427](https://github.com/mbryantms/folio/issues/1427)) ([572df29](https://github.com/mbryantms/folio/commit/572df2998f9e210e5ff1e9c761bb82e3409ea109))
* **api:** rate limits on search, metadata PATCH, collection writes and reorders ([#1432](https://github.com/mbryantms/folio/issues/1432)) ([c0387c5](https://github.com/mbryantms/folio/commit/c0387c550fc670c8145caf52715a3c374671ee93))
* **api:** rate-limit the remaining collection and admin metadata writes ([#1435](https://github.com/mbryantms/folio/issues/1435)) ([0e04d53](https://github.com/mbryantms/folio/commit/0e04d533e7c5946127bbc772761a1bbb9cacfca9))
* **completeness:** annuals and specials count toward completion when you choose ([#1429](https://github.com/mbryantms/folio/issues/1429)) ([69c9317](https://github.com/mbryantms/folio/commit/69c9317ddd89ee3f516a47526bb7d2bb7949cafd))
* **covers:** set a provider variant as the primary cover ([#1428](https://github.com/mbryantms/folio/issues/1428)) ([547739d](https://github.com/mbryantms/folio/commit/547739df31323b568c5406018e53f4648bc8483f))
* **export:** holdings CSV of series and issues ([#1419](https://github.com/mbryantms/folio/issues/1419)) ([2e345e2](https://github.com/mbryantms/folio/commit/2e345e28d5460d3de94f126ce09196a1730f7c8a))
* **metadata:** lock an issue field against provider updates ([#1418](https://github.com/mbryantms/folio/issues/1418)) ([79f1990](https://github.com/mbryantms/folio/commit/79f1990af3e6863f8d79efad25cf5afbc1301e4c))
* **rails:** list hidden rail items in settings and restore them ([#1414](https://github.com/mbryantms/folio/issues/1414)) ([183da63](https://github.com/mbryantms/folio/commit/183da636492b070598e061ef02dbf1171f32687b))
* **reader:** grayscale, invert, warmth and contrast filters; colour and zoom prefs follow the account ([#1407](https://github.com/mbryantms/folio/issues/1407)) ([13193f6](https://github.com/mbryantms/folio/commit/13193f66f3688b6d1588f1b236291d49eb1ce787))
* **reader:** touch pinch is transform zoom; chrome shows on first open for touch ([#1401](https://github.com/mbryantms/folio/issues/1401)) ([2af4b13](https://github.com/mbryantms/folio/commit/2af4b130301b7bc8ba9effe69463a88bca490ccd))
* **scanner:** encrypted archives raise a health finding and a scan stat ([#1398](https://github.com/mbryantms/folio/issues/1398)) ([68fe13d](https://github.com/mbryantms/folio/commit/68fe13d9ddb4fedac51c120c68869688c83d6919))
* **scanner:** optionally search providers for series a scan creates ([#1416](https://github.com/mbryantms/folio/issues/1416)) ([2bb63df](https://github.com/mbryantms/folio/commit/2bb63df4e0b37878ea5e1af6def57f74dbfff704))
* **web:** issue-view multi-select, related-section dedupe, palette actions ([#1395](https://github.com/mbryantms/folio/issues/1395)) ([ab56994](https://github.com/mbryantms/folio/commit/ab5699409f57c672d7f2e4a2ebb3fad6b1f19a4a))
* **writeback:** fill-missing mode and the primary cover apply on writeback libraries ([#1415](https://github.com/mbryantms/folio/issues/1415)) ([c70e7bb](https://github.com/mbryantms/folio/commit/c70e7bb29951045824b9aca486ee6d3169f76190))
* **writeback:** MetronInfo v1.x schema output with a tolerant parser ([#1402](https://github.com/mbryantms/folio/issues/1402)) ([0039b5c](https://github.com/mbryantms/folio/commit/0039b5c5f3d9b4499ac137b5076bbb4c484f9468))


### Fixed

* **admin:** admin user PATCH cannot demote or disable the last active admin ([#1437](https://github.com/mbryantms/folio/issues/1437)) ([fee505a](https://github.com/mbryantms/folio/commit/fee505a6ee637e7775703b30f34c665ba730ec68))
* **admin:** scan runs, scan batches and health issues walk every page ([#1399](https://github.com/mbryantms/folio/issues/1399)) ([24bb821](https://github.com/mbryantms/folio/commit/24bb821a8732e742ad530db84286047f4e7e177f))
* **api:** page uploads get a longer timeout than JSON routes ([#1421](https://github.com/mbryantms/folio/issues/1421)) ([85abeca](https://github.com/mbryantms/folio/commit/85abeca4a01c7e806060c38ef9e3b5a3a9aaec9c))
* **api:** removed and revoked content is hidden in collections, CBL entries and reading sessions ([#1394](https://github.com/mbryantms/folio/issues/1394)) ([8ab1bb2](https://github.com/mbryantms/folio/commit/8ab1bb2860407b2d506f124940062ed2c0c961fb))
* **api:** the visibility invariant covers OPDS collections, reading stats, markers, CBL stats and rail dismissals ([#1426](https://github.com/mbryantms/folio/issues/1426)) ([cfbe3dc](https://github.com/mbryantms/folio/commit/cfbe3dce43926b6715f6a26a932abc045de151a8))
* **auth:** external-id add and unlink require admin ([#1439](https://github.com/mbryantms/folio/issues/1439)) ([7560268](https://github.com/mbryantms/folio/commit/7560268c92843af230fd1c8e20b194927fc6a01d))
* **auth:** metadata apply, library refresh and bulk metadata edit require admin ([#1444](https://github.com/mbryantms/folio/issues/1444)) ([75b8269](https://github.com/mbryantms/folio/commit/75b82697e2ab010f116dda4f88c5da71b674c475))
* **auth:** OIDC sign-in survives duplicate /auth/oidc/start requests ([#1446](https://github.com/mbryantms/folio/issues/1446)) ([689ff78](https://github.com/mbryantms/folio/commit/689ff789c2d1b198c2f02bad3fdfc71ed2d8bc8f))
* **auth:** only active accounts authenticate; a pending admin no longer passes RequireAdmin ([#1443](https://github.com/mbryantms/folio/issues/1443)) ([fe8c23e](https://github.com/mbryantms/folio/commit/fe8c23eba0a412878ba13cf4813f955ffddd067c))
* **pwa:** offline reading keeps spread overrides and resolves Up Next without the network ([#1390](https://github.com/mbryantms/folio/issues/1390)) ([2c51bda](https://github.com/mbryantms/folio/commit/2c51bdac25f5e941054c99180a8539125b9eb371))
* **reader:** page-strip spread toggle on touch and keyboard, webtoon fit options, OCR alt text, label sizes ([#1393](https://github.com/mbryantms/folio/issues/1393)) ([d3c47ab](https://github.com/mbryantms/folio/commit/d3c47abfc21554977563c8648b592ecba30078f9))
* **reader:** settings popover rows fit a phone ([#1436](https://github.com/mbryantms/folio/issues/1436)) ([248ba4b](https://github.com/mbryantms/folio/commit/248ba4b581bbcab63f0c32df5f12cd6e4121194d))
* **scanner:** deep-validate run lifecycle ([#1442](https://github.com/mbryantms/folio/issues/1442)) ([bbe0ec4](https://github.com/mbryantms/folio/commit/bbe0ec4b517b7db82a7c2ccdc64f9e4761ebfcfd))
* **scanner:** person-slug race no longer aborts a rollup; batched stamp_done; projected dedupe lookup ([#1403](https://github.com/mbryantms/folio/issues/1403)) ([e7f8496](https://github.com/mbryantms/folio/commit/e7f84964079b6a25cbc837c558c72ae682ae535a))
* **server:** async upload I/O, explicit request body limits, tracing on every handler ([#1412](https://github.com/mbryantms/folio/issues/1412)) ([5eaa026](https://github.com/mbryantms/folio/commit/5eaa026d6972d8b40aad3fc1da424294a67dd3b2))
* **views:** text filter ops match LIKE metacharacters literally ([#1440](https://github.com/mbryantms/folio/issues/1440)) ([4316940](https://github.com/mbryantms/folio/commit/4316940f7c52fd3cb978c338080e9440520b38a7))
* **writeback:** ComicInfo carries the GTIN from UPC or ISBN ids and the arc number from the arc junction ([#1422](https://github.com/mbryantms/folio/issues/1422)) ([6c08b2c](https://github.com/mbryantms/folio/commit/6c08b2c609af4090d252c0d1e7578f2c65c3bd2a))
* **writeback:** external-ID edits reach the archive, series PATCH pins in one transaction, provenance covers number, notes and web URL ([#1400](https://github.com/mbryantms/folio/issues/1400)) ([60c4db4](https://github.com/mbryantms/folio/commit/60c4db40e4575da1f51a7633c0043446a19850f6))
* **writeback:** failed rewrites and a busy series mutex retry instead of returning Ok ([#1396](https://github.com/mbryantms/folio/issues/1396)) ([dc787ea](https://github.com/mbryantms/folio/commit/dc787ea7c2cd6ea7087bc4955d70502c80f3373f))
* **writeback:** sidecar composer reads junctions and the shared CSV splitter ([#1392](https://github.com/mbryantms/folio/issues/1392)) ([adb30ed](https://github.com/mbryantms/folio/commit/adb30ed0d0e00ac772ac659dd8f53badedf09f65))


### Changed

* **api:** duplicates page memoised per scan; health backup count cached; both on the perf harness ([#1405](https://github.com/mbryantms/folio/issues/1405)) ([7a51f6e](https://github.com/mbryantms/folio/commit/7a51f6e0c371fd986f7ff1f7ef1974294fd94d5e))
* **api:** OPDS recent feed pages through IssueCardRow; thumbnails get a five-minute private cache with ETag ([#1413](https://github.com/mbryantms/folio/issues/1413)) ([36440a5](https://github.com/mbryantms/folio/commit/36440a5f2f5c873e3fd39cd35a8d6ee800ac8f6e))


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.85 ([#1391](https://github.com/mbryantms/folio/issues/1391)) ([bbdf58b](https://github.com/mbryantms/folio/commit/bbdf58bc435383265276287f1923bafce3cd0732))
* update dependency @tanstack/react-virtual to v3.14.24 ([#1425](https://github.com/mbryantms/folio/issues/1425)) ([b962f67](https://github.com/mbryantms/folio/commit/b962f673cc01c43b5e4d67d81e5e4200bd097f6f))
* update dependency @types/node to v26.6.6 ([#1397](https://github.com/mbryantms/folio/issues/1397)) ([3dbc649](https://github.com/mbryantms/folio/commit/3dbc649605f6b7dccc3c1927b4f0bce5af39d49e))
* update dependency comictagger to v1.6.0b11.dev0 ([#1410](https://github.com/mbryantms/folio/issues/1410)) ([a950a79](https://github.com/mbryantms/folio/commit/a950a79e00690e3b378601e34e1167ae166fcb0d))
* update dependency lucide-react to v1.64.0 ([#1424](https://github.com/mbryantms/folio/issues/1424)) ([ed710d5](https://github.com/mbryantms/folio/commit/ed710d55344fca5901ea30adef3bde8bef29f3e1))
* update dependency oasdiff/oasdiff to v1.35.0 ([#1387](https://github.com/mbryantms/folio/issues/1387)) ([f39f25c](https://github.com/mbryantms/folio/commit/f39f25c0001e3653243d532e748481bb253d0168))
* update dependency python to 3.15 ([#1411](https://github.com/mbryantms/folio/issues/1411)) ([dbb7df8](https://github.com/mbryantms/folio/commit/dbb7df8d7c2613845320b7a9f47345a45ea9dc51))
* update redis:8-alpine docker digest to 21090af ([#1423](https://github.com/mbryantms/folio/issues/1423)) ([533aa9e](https://github.com/mbryantms/folio/commit/533aa9e2689f4c36dbb3f0bc54a68a4005fd1307))


### Build & CI

* Rust test shards fit a 72 GB runner ([#1438](https://github.com/mbryantms/folio/issues/1438)) ([517866a](https://github.com/mbryantms/folio/commit/517866a9a45bf8766d1d37b1b8189725d3e7ebbd))
* sidecar interop job reads Folio-written archives with ComicTagger and Metron-Tagger ([#1408](https://github.com/mbryantms/folio/issues/1408)) ([40924a9](https://github.com/mbryantms/folio/commit/40924a98ac567591cce9f705fe117dc063fcefe9))

## [0.70.0](https://github.com/mbryantms/folio/compare/v0.69.1...v0.70.0) (2026-10-31)


### Added

* **web:** the phone's Search tab opens the search sheet; no stray X on the modal ([#1384](https://github.com/mbryantms/folio/issues/1384)) ([99b6e35](https://github.com/mbryantms/folio/commit/99b6e35210eb87c36de4c0ef87ebc914c42c5aec))

## [0.69.1](https://github.com/mbryantms/folio/compare/v0.69.0...v0.69.1) (2026-10-31)


### Fixed

* **web:** phone bar that is the page's first element sits at the status bar ([#1383](https://github.com/mbryantms/folio/issues/1383)) ([fc22986](https://github.com/mbryantms/folio/commit/fc22986a40e4c8ac3684a5ca86e3640bd50efaa0))


### Dependencies

* update dependency @hookform/resolvers to v6.0.2 ([#1381](https://github.com/mbryantms/folio/issues/1381)) ([e1a45a8](https://github.com/mbryantms/folio/commit/e1a45a862deaa76f5e95adc8625a5d716ec08a6b))
* update dependency lucide-react to v1.63.0 ([#1379](https://github.com/mbryantms/folio/issues/1379)) ([2f8eaae](https://github.com/mbryantms/folio/commit/2f8eaae292a37ce086cbdbb74ad573e7f2f81802))
* update rust:1-slim-bookworm docker digest to 24707e7 ([#1382](https://github.com/mbryantms/folio/issues/1382)) ([2cf4b87](https://github.com/mbryantms/folio/commit/2cf4b875dd9e57f2501efe989fa2a21dcfbba7df))

## [0.69.0](https://github.com/mbryantms/folio/compare/v0.68.0...v0.69.0) (2026-10-31)


### Added

* **web:** one control-row order on every list surface, at every width ([#1377](https://github.com/mbryantms/folio/issues/1377)) ([08e7dfe](https://github.com/mbryantms/folio/commit/08e7dfebb454a71ee7e5faaf056a338c1f529950))

## [0.68.0](https://github.com/mbryantms/folio/compare/v0.67.2...v0.68.0) (2026-10-31)


### Added

* **web:** one top bar on phones — no shell topbar below md, Search tab ([#1376](https://github.com/mbryantms/folio/issues/1376)) ([f070840](https://github.com/mbryantms/folio/commit/f070840ff7146947d99c4d16addcd96abc00ee47))


### Fixed

* **web:** sticky sidebar rail so the iPad bounce moves the whole shell ([#1375](https://github.com/mbryantms/folio/issues/1375)) ([22e810c](https://github.com/mbryantms/folio/commit/22e810c99771437b382e50b10b1047b567b9bffa))


### Dependencies

* update node.js to v26 ([#1374](https://github.com/mbryantms/folio/issues/1374)) ([a60e353](https://github.com/mbryantms/folio/commit/a60e3533ee4d42f03e7f3f75087729b86118fafe))
* update rust crate globset to v0.4.21 ([#1371](https://github.com/mbryantms/folio/issues/1371)) ([96f5a51](https://github.com/mbryantms/folio/commit/96f5a51f25c04192d24efb93349d5ff33eb2d069))
* update rust crate zip to v9.1.3 ([#1373](https://github.com/mbryantms/folio/issues/1373)) ([32828f0](https://github.com/mbryantms/folio/commit/32828f0e38f14877a1c80a4e78f36f06bd741c63))

## [0.67.2](https://github.com/mbryantms/folio/compare/v0.67.1...v0.67.2) (2026-10-30)


### Dependencies

* update dependency pnpm to v12.16.1 ([#1370](https://github.com/mbryantms/folio/issues/1370)) ([b2edfc6](https://github.com/mbryantms/folio/commit/b2edfc6a2d64d8bfa43a88c661276bfd1c61c3e9))


### Build & CI

* **deny:** accept the 2026-10-29 zip / block-buffer / deepmerge advisories ([#1368](https://github.com/mbryantms/folio/issues/1368)) ([0fca173](https://github.com/mbryantms/folio/commit/0fca173f474b4709c393b9cf3ed9a5c9745d4a93))

## [0.67.1](https://github.com/mbryantms/folio/compare/v0.67.0...v0.67.1) (2026-10-30)


### Fixed

* **web:** accent underline for active tabs, themed toast buttons ([#1367](https://github.com/mbryantms/folio/issues/1367)) ([9fd77eb](https://github.com/mbryantms/folio/commit/9fd77eb86c74e991a9b319c27f95bd0d9ca1f998))


### Dependencies

* update dependency browserslist@&lt;4.28.9 to v4.29.5 ([#1361](https://github.com/mbryantms/folio/issues/1361)) ([301f679](https://github.com/mbryantms/folio/commit/301f6792d0e478f1dc8809861296fd413932c695))
* update dependency lucide-react to v1.62.0 ([#1365](https://github.com/mbryantms/folio/issues/1365)) ([1081d9b](https://github.com/mbryantms/folio/commit/1081d9b9fd65c74d766c4e4d554a11c7e6b13bdd))
* update dependency node to v26 ([#1356](https://github.com/mbryantms/folio/issues/1356)) ([369faae](https://github.com/mbryantms/folio/commit/369faae876ecd0de66e84b587331bcbfaba0834c))
* update dependency pnpm to v12.16.0 ([#1363](https://github.com/mbryantms/folio/issues/1363)) ([2d8426d](https://github.com/mbryantms/folio/commit/2d8426db79b2d887a3b33318da7b7e5613af81eb))
* update dependency postcss@&lt;8.5.10 to v8.5.32 ([#1362](https://github.com/mbryantms/folio/issues/1362)) ([7b40522](https://github.com/mbryantms/folio/commit/7b405229ae1369ef6f238da6983d267830e40d74))
* update dependency react-hook-form to v7.91.0 ([#1354](https://github.com/mbryantms/folio/issues/1354)) ([275389f](https://github.com/mbryantms/folio/commit/275389ff1c30f46541c838e7002349f79a916e7f))
* update node.js to 8579e5f ([#1357](https://github.com/mbryantms/folio/issues/1357)) ([cb9bf37](https://github.com/mbryantms/folio/commit/cb9bf3744de6b040b826d14b2a0fd2642c65dca1))
* update postgres:18-alpine docker digest to 10a5c69 ([#1359](https://github.com/mbryantms/folio/issues/1359)) ([a2304a5](https://github.com/mbryantms/folio/commit/a2304a52742b0893b9daf114d9d2dfe12fe941c8))
* update rust crate rustix to v1.1.6 ([#1364](https://github.com/mbryantms/folio/issues/1364)) ([5c456df](https://github.com/mbryantms/folio/commit/5c456df8d43ea29227c72b7df8030aba3a47aeb0))
* update tanstack ([#1360](https://github.com/mbryantms/folio/issues/1360)) ([31e7e6b](https://github.com/mbryantms/folio/commit/31e7e6b78438f2d880e92fbd678bd1d531035dd2))

## [0.67.0](https://github.com/mbryantms/folio/compare/v0.66.9...v0.67.0) (2026-10-26)


### Added

* **web:** corner radius and motion preferences ([#1350](https://github.com/mbryantms/folio/issues/1350)) ([430d3ad](https://github.com/mbryantms/folio/commit/430d3ad0573c2b0f92625ae5f1acbc1537d8ef79))


### Fixed

* **web:** import tw-animate-css so the shadcn open/close animations run ([#1337](https://github.com/mbryantms/folio/issues/1337)) ([0748362](https://github.com/mbryantms/folio/commit/074836227974dc65d9632f271482a2abe5b7f8c4))
* **web:** sheets take their caller's width again and pad their body ([#1351](https://github.com/mbryantms/folio/issues/1351)) ([ffb09ff](https://github.com/mbryantms/folio/commit/ffb09ff2bd20e895dd3e2bf6b7caf92acf30b46b))


### Dependencies

* lock file maintenance ([#1332](https://github.com/mbryantms/folio/issues/1332)) ([a203030](https://github.com/mbryantms/folio/commit/a203030fc60f16d7c063424adab3751bdd38d0fa))
* lock file maintenance ([#1335](https://github.com/mbryantms/folio/issues/1335)) ([caf96ed](https://github.com/mbryantms/folio/commit/caf96ed99c878820167e660873dadf0d5194cecd))
* lock file maintenance ([#1336](https://github.com/mbryantms/folio/issues/1336)) ([f13b9cb](https://github.com/mbryantms/folio/commit/f13b9cb863349bc95b2d8216305024486294beb3))
* update alpine:3 docker digest to be26560 ([#1334](https://github.com/mbryantms/folio/issues/1334)) ([6171525](https://github.com/mbryantms/folio/commit/61715253b07ba0cba4a82bbb334cebb6876366fd))
* update dependency next to v16.4.3 ([#1352](https://github.com/mbryantms/folio/issues/1352)) ([9ce7eed](https://github.com/mbryantms/folio/commit/9ce7eed645fcdcadecdd60beb2758b1ff7bc1cd0))
* update docker/login-action digest to 81c6f93 ([#1353](https://github.com/mbryantms/folio/issues/1353)) ([271cfa0](https://github.com/mbryantms/folio/commit/271cfa054d44b60674f4a8c1766f8f0dbbd68975))
* update nextjs monorepo to v16.4.3 ([#1349](https://github.com/mbryantms/folio/issues/1349)) ([6b640ab](https://github.com/mbryantms/folio/commit/6b640abe7cf5e87f3c0dca3c5bb5450cc17b4a9e))
* update web-dev-tooling (weekly) ([#1331](https://github.com/mbryantms/folio/issues/1331)) ([0b72973](https://github.com/mbryantms/folio/commit/0b7297396bd80c9dc9a8dffa68ad973fc0e1b0d9))


### Build & CI

* weekly refresh of the vendored shadcn components ([#1345](https://github.com/mbryantms/folio/issues/1345)) ([7d2eac7](https://github.com/mbryantms/folio/commit/7d2eac7bc17cd3d32517ab0d46bc9977f3a25ab5))

## [0.66.9](https://github.com/mbryantms/folio/compare/v0.66.8...v0.66.9) (2026-10-25)


### Build & CI

* mirror the accepted advisories into the OSV ignore list and gate the four ignore lists against drift ([#1329](https://github.com/mbryantms/folio/issues/1329)) ([2ab7ad0](https://github.com/mbryantms/folio/commit/2ab7ad0f0da368506be0bf7c2c1cc91b8a0a9508))

## [0.66.8](https://github.com/mbryantms/folio/compare/v0.66.7...v0.66.8) (2026-10-25)


### Fixed

* **web:** toolbar buttons match their inputs at 14px; phone bar leading strip never overruns the icons ([#1328](https://github.com/mbryantms/folio/issues/1328)) ([bacf17e](https://github.com/mbryantms/folio/commit/bacf17e5badf321b8ac32151212396e0e9731017))


### Dependencies

* update redis:8-alpine docker digest to 0bf6577 ([#1326](https://github.com/mbryantms/folio/issues/1326)) ([bdfb384](https://github.com/mbryantms/folio/commit/bdfb384653f6555f58f7f530d218f86b8bfd0187))

## [0.66.7](https://github.com/mbryantms/folio/compare/v0.66.6...v0.66.7) (2026-10-25)


### Fixed

* **web:** CBL reading list keeps its stats pills and overflow menu in the one pinned control row ([#1324](https://github.com/mbryantms/folio/issues/1324)) ([5084bf2](https://github.com/mbryantms/folio/commit/5084bf220c50e7436ee72852d2ed0444eea1cd54))
* **web:** home and custom pages pin card size and page actions under the topbar ([#1325](https://github.com/mbryantms/folio/issues/1325)) ([a25f1c1](https://github.com/mbryantms/folio/commit/a25f1c159b7e2a2ec6c175e8307426e9423ac687))


### Dependencies

* update postgres:18-alpine docker digest to 898c60c ([#1322](https://github.com/mbryantms/folio/issues/1322)) ([50c2af1](https://github.com/mbryantms/folio/commit/50c2af1ef9be94eee483a37fef3dc16b6bce55a2))

## [0.66.6](https://github.com/mbryantms/folio/compare/v0.66.5...v0.66.6) (2026-10-25)


### Fixed

* **web:** control rows pin under the topbar by content, at every width ([#1321](https://github.com/mbryantms/folio/issues/1321)) ([bb33272](https://github.com/mbryantms/folio/commit/bb33272f3905e835b8e3cd26276303200b639fa6))


### Dependencies

* update dependency @tanstack/react-virtual to v3.14.22 ([#1319](https://github.com/mbryantms/folio/issues/1319)) ([28be486](https://github.com/mbryantms/folio/commit/28be48617b78e339334327c6288f8a7196e2cc88))

## [0.66.5](https://github.com/mbryantms/folio/compare/v0.66.4...v0.66.5) (2026-10-25)


### Fixed

* **web:** bookmarks title shares the phone controls row; View options is the four-squares icon everywhere ([#1318](https://github.com/mbryantms/folio/issues/1318)) ([d244520](https://github.com/mbryantms/folio/commit/d244520a5db2e0a04b651b7af21258a7395ac521))


### Dependencies

* update dependency zustand to v5.0.16 ([#1315](https://github.com/mbryantms/folio/issues/1315)) ([eedfea8](https://github.com/mbryantms/folio/commit/eedfea86f3a899343f5e467078ec946454487c3e))
* update rust:1-slim-bookworm docker digest to 86234e8 ([#1316](https://github.com/mbryantms/folio/issues/1316)) ([782e04e](https://github.com/mbryantms/folio/commit/782e04e964c133ddbf5329b3e26e8a60a50293ba))

## [0.66.4](https://github.com/mbryantms/folio/compare/v0.66.3...v0.66.4) (2026-10-25)


### Fixed

* **web:** creator role sections scroll as rails at every viewport width ([#1313](https://github.com/mbryantms/folio/issues/1313)) ([75b49a6](https://github.com/mbryantms/folio/commit/75b49a6e8f4eb41ba13824a29311f75d2ec506ec))

## [0.66.3](https://github.com/mbryantms/folio/compare/v0.66.2...v0.66.3) (2026-10-25)


### Fixed

* **ui:** segmented groups no longer swallow touch taps; overlay headers left-aligned everywhere ([#1310](https://github.com/mbryantms/folio/issues/1310)) ([6af4005](https://github.com/mbryantms/folio/commit/6af4005dfcdf99c7036e6833b17a5af168ef8240))

## [0.66.2](https://github.com/mbryantms/folio/compare/v0.66.1...v0.66.2) (2026-10-24)


### Build & CI

* gated production deploy — the release records a GitHub Deployment, the compose host pulls it ([#1308](https://github.com/mbryantms/folio/issues/1308)) ([aff7af2](https://github.com/mbryantms/folio/commit/aff7af26aa3324058aef7959899d04ca51763de3))

## [0.66.1](https://github.com/mbryantms/folio/compare/v0.66.0...v0.66.1) (2026-10-24)


### Fixed

* **issue:** move the closing note from the header to the Notes tab ([#1306](https://github.com/mbryantms/folio/issues/1306)) ([952b3ae](https://github.com/mbryantms/folio/commit/952b3ae77678498036b8cedff0b3f5a4c6d1a090))
* **metadata:** compare-view defaults pick the surer match on ties and count junctions by distinct entries ([#1307](https://github.com/mbryantms/folio/issues/1307)) ([4ea1a44](https://github.com/mbryantms/folio/commit/4ea1a44e5002fcc9ff288da9d630b60fb76c7852))
* **scanner:** Duplicate provider ID findings name both files and the fix; base-only barcodes stop colliding ([#1305](https://github.com/mbryantms/folio/issues/1305)) ([c17c089](https://github.com/mbryantms/folio/commit/c17c08930f5c16d5992a8be3acb8ff19f843229a))


### Dependencies

* update dependency cronstrue to v3.38.0 ([#1302](https://github.com/mbryantms/folio/issues/1302)) ([887ba1a](https://github.com/mbryantms/folio/commit/887ba1a1dba7eb2923a7097e2470162bcaf7a144))
* update node.js to 55fb5f5 ([#1304](https://github.com/mbryantms/folio/issues/1304)) ([58315d4](https://github.com/mbryantms/folio/commit/58315d43ed059f29ed5c4e0fc1b87d3fc0bb3b37))


### Build & CI

* give the summary gates 15 minutes — a runner stall cancelled one and blocked a green PR ([#1301](https://github.com/mbryantms/folio/issues/1301)) ([5f7de4f](https://github.com/mbryantms/folio/commit/5f7de4fbc8cd222dee1d9834a8d13ad80a0911d7))

## [0.66.0](https://github.com/mbryantms/folio/compare/v0.65.2...v0.66.0) (2026-10-24)


### Added

* **offline:** download the next issues of a reading list or collection, kept in list order ([#1296](https://github.com/mbryantms/folio/issues/1296)) ([00296e9](https://github.com/mbryantms/folio/commit/00296e9f16f9185487fe896626252a09c3975eef))


### Fixed

* **ui:** tab strips scroll horizontally only — iOS dragged the labels up and down ([#1297](https://github.com/mbryantms/folio/issues/1297)) ([aacbcdb](https://github.com/mbryantms/folio/commit/aacbcdbbade6bc381f772362044b918ee148e51c))


### Dependencies

* update dependency @ai-sdk/provider-utils@&lt;4.0.34 to v4.0.62 ([#1293](https://github.com/mbryantms/folio/issues/1293)) ([059a20e](https://github.com/mbryantms/folio/commit/059a20eecd36cb26e77d956c0b3ad9fe67aeaf35))
* update dependency lucide-react to v1.61.0 ([#1294](https://github.com/mbryantms/folio/issues/1294)) ([7dfaf07](https://github.com/mbryantms/folio/commit/7dfaf07416afaa7582f2c327ac46572c98afca42))
* update dependency oasdiff/oasdiff to v1.34.1 ([#1300](https://github.com/mbryantms/folio/issues/1300)) ([cca2963](https://github.com/mbryantms/folio/commit/cca29638a6e06ad65781decac37dbd72618f9a68))
* update dependency pnpm to v12.15.0 ([#1295](https://github.com/mbryantms/folio/issues/1295)) ([31660b1](https://github.com/mbryantms/folio/commit/31660b17b02b196e8259d0f61c26b31c01c64bd0))


### Build & CI

* clear the zod and crypto-bigint advisories that redden every PR ([#1298](https://github.com/mbryantms/folio/issues/1298)) ([08a7b63](https://github.com/mbryantms/folio/commit/08a7b638ff321e6e7a128a9851cce7efb71ffc4c))

## [0.65.2](https://github.com/mbryantms/folio/compare/v0.65.1...v0.65.2) (2026-10-23)


### Dependencies

* ctutils 0.4.3 -&gt; 0.4.5 (RUSTSEC-2026-0385) ([#1292](https://github.com/mbryantms/folio/issues/1292)) ([e678a5b](https://github.com/mbryantms/folio/commit/e678a5b9a0772e7307962e8713535aa9bc023224))
* update dependency @scalar/api-reference-react to v0.9.82 ([#1291](https://github.com/mbryantms/folio/issues/1291)) ([64a38bf](https://github.com/mbryantms/folio/commit/64a38bf4d9cceb52f23a34d9d1230133213f3dce))
* update dependency cronstrue to v3.37.0 ([#1289](https://github.com/mbryantms/folio/issues/1289)) ([af4aa4a](https://github.com/mbryantms/folio/commit/af4aa4a864e2d55bf3481ee12ea407bb691f01d4))
* update swatinem/rust-cache digest to d1527c8 ([#1288](https://github.com/mbryantms/folio/issues/1288)) ([f1b9e3f](https://github.com/mbryantms/folio/commit/f1b9e3f86fa7368a8280e6562ea4176ca4f0269a))

## [0.65.1](https://github.com/mbryantms/folio/compare/v0.65.0...v0.65.1) (2026-10-23)


### Fixed

* **admin:** stop clear-queue dialog buttons overflowing their neighbours ([#1287](https://github.com/mbryantms/folio/issues/1287)) ([1a8e52e](https://github.com/mbryantms/folio/commit/1a8e52e9a0fe2cdf8cd3e9d0c1dda0a529f21cc1))
* **jobs:** poll Redis every 500 ms — apalis 1.0 workers parked until the 30 s heartbeat ([#1286](https://github.com/mbryantms/folio/issues/1286)) ([5d95657](https://github.com/mbryantms/folio/commit/5d95657c1726ce6fa82ffa58dec1c88da37eceef))


### Dependencies

* update dependency cronstrue to v3.34.0 ([#1281](https://github.com/mbryantms/folio/issues/1281)) ([6d7892d](https://github.com/mbryantms/folio/commit/6d7892d80611220b35cfe61309ea0ebacf000546))
* update dependency cronstrue to v3.35.0 ([#1283](https://github.com/mbryantms/folio/issues/1283)) ([890ccae](https://github.com/mbryantms/folio/commit/890ccaeabd65f85477a2ca2ffac8440ea98ad86a))
* update dependency cronstrue to v3.36.0 ([#1284](https://github.com/mbryantms/folio/issues/1284)) ([f12b72b](https://github.com/mbryantms/folio/commit/f12b72b6adefd10aea03faebec40a171b54c675d))
* update dependency lucide-react to v1.60.0 ([#1285](https://github.com/mbryantms/folio/issues/1285)) ([2fff88d](https://github.com/mbryantms/folio/commit/2fff88d147b820583149e17ed93a5f373ad28b8a))

## [0.65.0](https://github.com/mbryantms/folio/compare/v0.64.1...v0.65.0) (2026-10-22)


### Added

* **admin:** series-level and bulk confirm for pending removals ([#1278](https://github.com/mbryantms/folio/issues/1278)) ([a82e3f0](https://github.com/mbryantms/folio/commit/a82e3f0b66e3dd969496af434c7f3114e52053db))


### Fixed

* **series:** hide soft-deleted series from every list surface ([#1277](https://github.com/mbryantms/folio/issues/1277)) ([41d3f69](https://github.com/mbryantms/folio/commit/41d3f69c9f3a0fb0e58cbbab8a344ab884c7cc64))


### Dependencies

* update dependency @tanstack/react-query to v5.104.5 ([#1280](https://github.com/mbryantms/folio/issues/1280)) ([8f360da](https://github.com/mbryantms/folio/commit/8f360da906521fc2c6c1d88cd861d9fa39c37075))

## [0.64.1](https://github.com/mbryantms/folio/compare/v0.64.0...v0.64.1) (2026-10-22)


### Fixed

* **series:** phone stat row tiles 2x2 like the issue page ([#1272](https://github.com/mbryantms/folio/issues/1272)) ([6c71736](https://github.com/mbryantms/folio/commit/6c717367b186397ffad1b9d86bf95c6b8ec37139))


### Dependencies

* tokio 1.54.0 -&gt; 1.54.1 (RUSTSEC-2026-0384) ([#1276](https://github.com/mbryantms/folio/issues/1276)) ([f9b49ed](https://github.com/mbryantms/folio/commit/f9b49ed12fcc7c83a2bf9bcabf00fc30b22f1a25))
* update dependency @hookform/resolvers to v6 ([#1271](https://github.com/mbryantms/folio/issues/1271)) ([63b61a2](https://github.com/mbryantms/folio/commit/63b61a2c00c5f5ea3c04c384216accb8b04db301))
* update dependency browserslist@&lt;4.28.9 to v4.29.4 ([#1275](https://github.com/mbryantms/folio/issues/1275)) ([fd62f4c](https://github.com/mbryantms/folio/commit/fd62f4c51a32769a5e4a33b94b5eac17347aca7c))
* update dependency cronstrue to v3.33.0 ([#1270](https://github.com/mbryantms/folio/issues/1270)) ([2139ed6](https://github.com/mbryantms/folio/commit/2139ed67be6e0221a1bb249754ea3b2cdc9c58b1))


### Build & CI

* tolerate npm registry outages in the PR-gating pnpm audit steps ([#1274](https://github.com/mbryantms/folio/issues/1274)) ([259b071](https://github.com/mbryantms/folio/commit/259b07164360b2090ca839f05c9b0d71cffe0cf2))

## [0.64.0](https://github.com/mbryantms/folio/compare/v0.63.2...v0.64.0) (2026-10-22)


### Added

* **web:** one visible control size on every pointer, 44px invisible tap area on touch ([#1268](https://github.com/mbryantms/folio/issues/1268)) ([88f085e](https://github.com/mbryantms/folio/commit/88f085ebba2f80583383951080e163a6b1fb8a0a))

## [0.63.2](https://github.com/mbryantms/folio/compare/v0.63.1...v0.63.2) (2026-10-22)


### Fixed

* **web:** floor the bookmarks sort select, series clear, and CBL pills on touch ([#1266](https://github.com/mbryantms/folio/issues/1266)) ([9d1a897](https://github.com/mbryantms/folio/commit/9d1a897fb9dced1d423c5f764983bcd0859f4848))

## [0.63.1](https://github.com/mbryantms/folio/compare/v0.63.0...v0.63.1) (2026-10-21)


### Fixed

* **web:** scroll to and focus the series tab a menu navigation opens ([#1265](https://github.com/mbryantms/folio/issues/1265)) ([8e098eb](https://github.com/mbryantms/folio/commit/8e098eb75b9723188facb3558dba9156d9904505))


### Dependencies

* update dependency oasdiff/oasdiff to v1.34.0 ([#1264](https://github.com/mbryantms/folio/issues/1264)) ([17da3fa](https://github.com/mbryantms/folio/commit/17da3fa2e9f47ef4da3157c72429f7c0dd96c716))
* update dependency postcss@&lt;8.5.10 to v8.5.31 ([#1262](https://github.com/mbryantms/folio/issues/1262)) ([b4c3356](https://github.com/mbryantms/folio/commit/b4c3356f99638dfa34312be84adfbe159a44a79c))

## [0.63.0](https://github.com/mbryantms/folio/compare/v0.62.2...v0.63.0) (2026-10-21)


### Added

* **bookmarks:** closing notes, expand in place, sort, series filter, counts ([#1260](https://github.com/mbryantms/folio/issues/1260)) ([e4be665](https://github.com/mbryantms/folio/commit/e4be665db5bd17357ee470eb4bc6536bc04458a7))
* **reader:** rate, note, and review from the end-of-issue card ([#1258](https://github.com/mbryantms/folio/issues/1258)) ([9bba4e2](https://github.com/mbryantms/folio/commit/9bba4e268d2ca68a8c922c1d5b06e16eb65ba27f))


### Dependencies

* update rust crate lru to 0.19 ([#1259](https://github.com/mbryantms/folio/issues/1259)) ([36315f5](https://github.com/mbryantms/folio/commit/36315f5b0716cb5d4cc0c299b00a4dd347ffb817))

## [0.62.2](https://github.com/mbryantms/folio/compare/v0.62.1...v0.62.2) (2026-10-21)


### Fixed

* **web:** uniform toolbar control heights + reading-log widgets that fit their cards ([#1256](https://github.com/mbryantms/folio/issues/1256)) ([64c3064](https://github.com/mbryantms/folio/commit/64c3064e548f89ba703d7b311fef9eaaad945159))

## [0.62.1](https://github.com/mbryantms/folio/compare/v0.62.0...v0.62.1) (2026-10-21)


### Dependencies

* apalis + apalis-redis + redis 1.0 (replaces [#379](https://github.com/mbryantms/folio/issues/379)) ([#1254](https://github.com/mbryantms/folio/issues/1254)) ([04460f5](https://github.com/mbryantms/folio/commit/04460f54aac98f3ae101815d77ccc6f8313394b8))

## [0.62.0](https://github.com/mbryantms/folio/compare/v0.61.0...v0.62.0) (2026-10-21)


### Added

* **web:** stick the desktop library toolbar under the topbar ([#1253](https://github.com/mbryantms/folio/issues/1253)) ([e3fa211](https://github.com/mbryantms/folio/commit/e3fa211096e79e7307321a4a7b0fedf190c109df))


### Fixed

* **web:** floor every toolbar control at 44px on touch, not just buttons ([#1251](https://github.com/mbryantms/folio/issues/1251)) ([15e8279](https://github.com/mbryantms/folio/commit/15e827961ef6511ba7574fb47bf3a5fc54fa0cea))

## [0.61.0](https://github.com/mbryantms/folio/compare/v0.60.1...v0.61.0) (2026-10-21)


### Added

* **web:** one-row phone chrome for grid and detail pages ([#1249](https://github.com/mbryantms/folio/issues/1249)) ([b706112](https://github.com/mbryantms/folio/commit/b7061123bec38df611f7706a9ae02e4529762428))


### Dependencies

* update dependency @tanstack/react-query to v5.104.4 ([#1248](https://github.com/mbryantms/folio/issues/1248)) ([46cdcac](https://github.com/mbryantms/folio/commit/46cdcac9e25edac05034d1e5bbc9c25d7f86b484))

## [0.60.1](https://github.com/mbryantms/folio/compare/v0.60.0...v0.60.1) (2026-10-20)


### Fixed

* **views:** name the issue-level built-in "Recently finished issues" ([#1246](https://github.com/mbryantms/folio/issues/1246)) ([0f4a231](https://github.com/mbryantms/folio/commit/0f4a23173acab905171491fa4d56dae374845ba8))

## [0.60.0](https://github.com/mbryantms/folio/compare/v0.59.1...v0.60.0) (2026-10-20)


### Added

* **views:** bring issue filters to parity with series and add wave-2 built-ins ([#1245](https://github.com/mbryantms/folio/issues/1245)) ([296d174](https://github.com/mbryantms/folio/commit/296d1749491c790767af60a2e1fbf6a869acd3fe))


### Dependencies

* lock file maintenance ([#1230](https://github.com/mbryantms/folio/issues/1230)) ([87d6c8c](https://github.com/mbryantms/folio/commit/87d6c8c69941e2c0d368875ce6a979364a2b135a))
* update dependency @hookform/resolvers to v5.9.2 ([#1244](https://github.com/mbryantms/folio/issues/1244)) ([e585d95](https://github.com/mbryantms/folio/commit/e585d9514efd56f698dfb5cda8d09103c6ae5473))
* update dependency lucide-react to v1.59.0 ([#1243](https://github.com/mbryantms/folio/issues/1243)) ([9d265eb](https://github.com/mbryantms/folio/commit/9d265eb505edd818c3c3593a0a4f1ec91dc01f60))

## [0.59.1](https://github.com/mbryantms/folio/compare/v0.59.0...v0.59.1) (2026-10-19)


### Fixed

* **web:** WCAG 2.5.3 Label in Name on the search trigger + reader page counter; axe-core 4.14 ([#1240](https://github.com/mbryantms/folio/issues/1240)) ([665ef6c](https://github.com/mbryantms/folio/commit/665ef6cd16d07ba150601234d40bab24086811cc))


### Dependencies

* update dependency @ai-sdk/provider-utils@&lt;4.0.34 to v4.0.61 ([#1241](https://github.com/mbryantms/folio/issues/1241)) ([9df5031](https://github.com/mbryantms/folio/commit/9df5031458038073365754db8e8b11f70da43692))
* update dependency @scalar/api-reference-react to v0.9.81 ([#1235](https://github.com/mbryantms/folio/issues/1235)) ([8dc0b5b](https://github.com/mbryantms/folio/commit/8dc0b5b0c52773b146a3611adc04c59a7ff6081b))
* update dependency eslint to v10.13.0 ([#1236](https://github.com/mbryantms/folio/issues/1236)) ([a7d1c0f](https://github.com/mbryantms/folio/commit/a7d1c0fcde2308375ffdb9066dc3d8e3859af47d))
* update dependency pnpm to v12.14.0 ([#1223](https://github.com/mbryantms/folio/issues/1223)) ([796ad62](https://github.com/mbryantms/folio/commit/796ad62347fe4aed74e0555793838e298492925c))
* update rust crate zip to v9.0.4 ([#1232](https://github.com/mbryantms/folio/issues/1232)) ([d4bff0f](https://github.com/mbryantms/folio/commit/d4bff0fd1099a4e564f70c3e40c843d979c11b26))
* update taiki-e/install-action digest to 8cca091 ([#1238](https://github.com/mbryantms/folio/issues/1238)) ([451cca6](https://github.com/mbryantms/folio/commit/451cca64175ee2b6a44833dc8ce4f9ad33cc53ff))
* update web-dev-tooling (weekly) ([#1229](https://github.com/mbryantms/folio/issues/1229)) ([d82d768](https://github.com/mbryantms/folio/commit/d82d76858637bcca64d65815e39a1d2b3b98c467))


### Build & CI

* **deny:** ignore zip &lt;9 extraction advisories stuck behind candle / tesseract-rs pins ([#1239](https://github.com/mbryantms/folio/issues/1239)) ([bfd6b10](https://github.com/mbryantms/folio/commit/bfd6b10f504bc5fa2fcdeca2aec5d0b81d5ac191))

## [0.59.0](https://github.com/mbryantms/folio/compare/v0.58.2...v0.59.0) (2026-10-19)


### Added

* **views:** group the Views index and tuck reading-list updates into a menu ([#1234](https://github.com/mbryantms/folio/issues/1234)) ([f562a7a](https://github.com/mbryantms/folio/commit/f562a7aed1c22ad69b67312bf75d027c33248c1a))


### Dependencies

* update dependency @ai-sdk/provider-utils@&lt;4.0.34 to v4.0.60 ([#1226](https://github.com/mbryantms/folio/issues/1226)) ([9446fc4](https://github.com/mbryantms/folio/commit/9446fc4eff9d6a1765c21bdffe0611e45b5ed430))
* update dependency @tanstack/react-virtual to v3.14.20 ([#1222](https://github.com/mbryantms/folio/issues/1222)) ([5df5b1c](https://github.com/mbryantms/folio/commit/5df5b1c900f1678f1faac9dffa6dab5469e2eb83))
* update dependency @tanstack/react-virtual to v3.14.21 ([#1233](https://github.com/mbryantms/folio/issues/1233)) ([2ebaca6](https://github.com/mbryantms/folio/commit/2ebaca6aa7c1d8a49a547c6072884601827fbb18))
* update dependency lucide-react to v1.58.0 ([#1231](https://github.com/mbryantms/folio/issues/1231)) ([1832e22](https://github.com/mbryantms/folio/commit/1832e22cce6857e583ad2e97dd5d5fb398dbca05))
* update dependency undici@&gt;=7.0.0 &lt;7.29.2 to v7.30.1 ([#1225](https://github.com/mbryantms/folio/issues/1225)) ([576831f](https://github.com/mbryantms/folio/commit/576831f8679e0fb0efabcb5543f926e26a2bdab1))
* update nextjs monorepo to v16.4.2 ([#1227](https://github.com/mbryantms/folio/issues/1227)) ([e738431](https://github.com/mbryantms/folio/commit/e7384312ce8eaf7c753a7afe942852de142e2f9c))
* update rust:1-slim-bookworm docker digest to a24e292 ([#1228](https://github.com/mbryantms/folio/issues/1228)) ([c285bdd](https://github.com/mbryantms/folio/commit/c285bddf42e39c782be33f194a0e7cd1180fb109))

## [0.58.2](https://github.com/mbryantms/folio/compare/v0.58.1...v0.58.2) (2026-10-18)


### Fixed

* **reader:** never write the previous issue's page against a new issue ([#1221](https://github.com/mbryantms/folio/issues/1221)) ([6efd916](https://github.com/mbryantms/folio/commit/6efd916dc6fab9431dae6ea5b05a67878ff18cbc))


### Dependencies

* update dependency @ai-sdk/provider-utils@&lt;4.0.34 to v4.0.59 ([#1218](https://github.com/mbryantms/folio/issues/1218)) ([b20b61b](https://github.com/mbryantms/folio/commit/b20b61b10d3b4a412541d9dc70f915a228e498ff))
* update dependency @tanstack/react-query to v5.104.3 ([#1220](https://github.com/mbryantms/folio/issues/1220)) ([834239d](https://github.com/mbryantms/folio/commit/834239d84df843f888a789faf18c0914ac0adab2))

## [0.58.1](https://github.com/mbryantms/folio/compare/v0.58.0...v0.58.1) (2026-10-18)


### Fixed

* **web:** amber Fetch metadata only when issues need fetching ([#1217](https://github.com/mbryantms/folio/issues/1217)) ([06b20d6](https://github.com/mbryantms/folio/commit/06b20d6bf9f3fd1c24d4c2209fe24a8fdb11333b))


### Dependencies

* update rust to v1.99.1 ([#1215](https://github.com/mbryantms/folio/issues/1215)) ([0b657df](https://github.com/mbryantms/folio/commit/0b657dfeb3e1edbe2445a71421c3d5e437cf93a0))

## [0.58.0](https://github.com/mbryantms/folio/compare/v0.57.1...v0.58.0) (2026-10-17)


### Added

* **web:** rework the series Metadata tab layout ([#1214](https://github.com/mbryantms/folio/issues/1214)) ([6d4384e](https://github.com/mbryantms/folio/commit/6d4384e6ed0dc388f43d5d21d17fe3aca4f09aca))


### Dependencies

* update dependency @ai-sdk/provider-utils@&lt;4.0.34 to v4.0.58 ([#1203](https://github.com/mbryantms/folio/issues/1203)) ([ff857dd](https://github.com/mbryantms/folio/commit/ff857ddd45f6df175b2c327965fca00d25ce8b61))
* update dependency @playwright/test to v1.64.1 ([#1209](https://github.com/mbryantms/folio/issues/1209)) ([688d276](https://github.com/mbryantms/folio/commit/688d276260ae0f0b020aef5ed11950a35d00b4fa))
* update dependency @tanstack/react-virtual to v3.14.18 ([#1201](https://github.com/mbryantms/folio/issues/1201)) ([65c5452](https://github.com/mbryantms/folio/commit/65c545275ce3a44455d7b0f0a0eaec80f44e8f73))
* update dependency @tanstack/react-virtual to v3.14.19 ([#1204](https://github.com/mbryantms/folio/issues/1204)) ([dbe032c](https://github.com/mbryantms/folio/commit/dbe032c945881dd4cad93106bee5fda147f205ab))
* update dependency lucide-react to v1.56.0 ([#1199](https://github.com/mbryantms/folio/issues/1199)) ([807dea4](https://github.com/mbryantms/folio/commit/807dea4bee4febd745bdc409518e2710ab921c8c))
* update dependency lucide-react to v1.57.0 ([#1207](https://github.com/mbryantms/folio/issues/1207)) ([1a372bc](https://github.com/mbryantms/folio/commit/1a372bcf110b2638572aff38cdbcc7a053ec9bf6))
* update dependency next to v16.4.1 ([#1212](https://github.com/mbryantms/folio/issues/1212)) ([c212519](https://github.com/mbryantms/folio/commit/c212519166c09dbb4e01642618d61d588a5a1d85))
* update dependency pnpm to v12.13.0 ([#1202](https://github.com/mbryantms/folio/issues/1202)) ([ca1f46d](https://github.com/mbryantms/folio/commit/ca1f46d476288586c0a4dd6000ed1dbd3e2fbdab))
* update nextjs monorepo to v16.4.1 ([#1211](https://github.com/mbryantms/folio/issues/1211)) ([cbb77fc](https://github.com/mbryantms/folio/commit/cbb77fc59763a861e8f394a075503daeeefbf5b5))
* update node.js to a5f4366 ([#1213](https://github.com/mbryantms/folio/issues/1213)) ([0e61764](https://github.com/mbryantms/folio/commit/0e61764b6e81d7876cb65d59afc607ad2d05408f))
* update react to v19.3.1 ([#1210](https://github.com/mbryantms/folio/issues/1210)) ([83d9667](https://github.com/mbryantms/folio/commit/83d966785856a1f360b5766ce4b85c4a1072a774))
* update rust crate tokio to v1.53.3 ([#1206](https://github.com/mbryantms/folio/issues/1206)) ([0f01d9e](https://github.com/mbryantms/folio/commit/0f01d9ec835bb0f92d0b07640b950a1916248766))
* update rust crate zip to v9.0.3 ([#1205](https://github.com/mbryantms/folio/issues/1205)) ([25551cd](https://github.com/mbryantms/folio/commit/25551cdd76cc2987e01932a827ae5d5c3cc26813))

## [0.57.1](https://github.com/mbryantms/folio/compare/v0.57.0...v0.57.1) (2026-10-15)


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.80 ([#1194](https://github.com/mbryantms/folio/issues/1194)) ([ef973a5](https://github.com/mbryantms/folio/commit/ef973a5ef3b05c79b4d1982eb74c81deeb2849a9))
* update dependency @tanstack/react-table to v9.3.1 ([#1195](https://github.com/mbryantms/folio/issues/1195)) ([c4bb7e7](https://github.com/mbryantms/folio/commit/c4bb7e7e61f59af2011d552542ffdd260c40f3d4))
* update dependency postcss@&lt;8.5.10 to v8.5.30 ([#1197](https://github.com/mbryantms/folio/issues/1197)) ([3252409](https://github.com/mbryantms/folio/commit/32524091928636527aec368a43114d82a91f7889))
* update dependency zod to v4.6.7 ([#1193](https://github.com/mbryantms/folio/issues/1193)) ([71ee935](https://github.com/mbryantms/folio/commit/71ee93579aa1fe3183f8c769bc3c1ce47ef554a1))
* update radix-ui ([#1198](https://github.com/mbryantms/folio/issues/1198)) ([4b09eb6](https://github.com/mbryantms/folio/commit/4b09eb69fa286e57a1240214160a972c16514d42))
* update rust crate sha2 to v0.11.1 ([#1196](https://github.com/mbryantms/folio/issues/1196)) ([a4c7157](https://github.com/mbryantms/folio/commit/a4c715743bcff537ffe377a23f6f5b021f1ff95a))
* update rust crate syn to v3.0.9 ([#1191](https://github.com/mbryantms/folio/issues/1191)) ([c12641e](https://github.com/mbryantms/folio/commit/c12641ed1b31b299d2315b248a8875719294b81d))

## [0.57.0](https://github.com/mbryantms/folio/compare/v0.56.3...v0.57.0) (2026-10-15)


### Added

* **covers:** admin cover picks — issue cover page + series cover issue (post-audit T4.2) ([#1181](https://github.com/mbryantms/folio/issues/1181)) ([ada7059](https://github.com/mbryantms/folio/commit/ada70592254df446d853582e8c35d6d8ec9f9849))
* **reader:** collection order drives next-up / prev-up; Continue on collection pages (post-audit T4.1) ([#1180](https://github.com/mbryantms/folio/issues/1180)) ([23bcb47](https://github.com/mbryantms/folio/commit/23bcb47e2818b1c89404af4db5f4b8d72bc2c0d3))
* **reader:** per-series reader overrides follow the account (post-audit T4.4) ([#1185](https://github.com/mbryantms/folio/issues/1185)) ([bd7918b](https://github.com/mbryantms/folio/commit/bd7918b07f083c351665a0144429aa6d3b778a17))


### Fixed

* **ci:** rustls 0.23.46 for the four 2026-10 advisories; unflake the shared marker_write bucket test ([#1186](https://github.com/mbryantms/folio/issues/1186)) ([e3e564d](https://github.com/mbryantms/folio/commit/e3e564d2c6466d6d95848275ffcb383be9823c52))


### Dependencies

* update dependency @tanstack/react-virtual to v3.14.16 ([#1188](https://github.com/mbryantms/folio/issues/1188)) ([416e817](https://github.com/mbryantms/folio/commit/416e8173f484f861e15499bb713beaafbabf75b1))
* update dependency @tanstack/react-virtual to v3.14.17 ([#1190](https://github.com/mbryantms/folio/issues/1190)) ([5fcd71b](https://github.com/mbryantms/folio/commit/5fcd71b3b22646c08f8ea3154f5d5aa942b12667))
* update dependency cronstrue to v3.32.0 ([#1189](https://github.com/mbryantms/folio/issues/1189)) ([dfdc36c](https://github.com/mbryantms/folio/commit/dfdc36c7cc0e0c300a428d03c808579f7a39a5ac))
* update google/osv-scanner-action action to v2.7.0 ([#1182](https://github.com/mbryantms/folio/issues/1182)) ([ffab652](https://github.com/mbryantms/folio/commit/ffab652aa189e91135836df275f3bdf016bcde7d))
* update taiki-e/install-action digest to 1168f68 ([#1184](https://github.com/mbryantms/folio/issues/1184)) ([fe93228](https://github.com/mbryantms/folio/commit/fe93228fc205798fe548e592c7d1141de70d58c7))

## [0.56.3](https://github.com/mbryantms/folio/compare/v0.56.2...v0.56.3) (2026-10-15)


### Fixed

* **bulk:** honest failure counts, atomic bulk progress writes, multi-field bulk edit (post-audit T3.7) ([#1178](https://github.com/mbryantms/folio/issues/1178)) ([1aba94a](https://github.com/mbryantms/folio/commit/1aba94ac3e445e630270c95ec45aa665e491c07c))
* **metadata:** correlate the apply dialog's wait to its own run, never claim success on timeout ([#1169](https://github.com/mbryantms/folio/issues/1169)) ([60bbec2](https://github.com/mbryantms/folio/commit/60bbec213fe143639dbfd8b1e4a536c1537ca8b3))
* **metadata:** stamp the local-DB probe cache with nanosecond mtime; make the swap test deterministic ([#1171](https://github.com/mbryantms/folio/issues/1171)) ([a5043cb](https://github.com/mbryantms/folio/commit/a5043cb285fa118e7e627c09e6216000530a2e90))
* post-audit roadmap Phase 1 — reader finish/progress/error states, atomic progress merge, release-date sort ([#1165](https://github.com/mbryantms/folio/issues/1165)) ([fb7d35c](https://github.com/mbryantms/folio/commit/fb7d35c01269fe7642e3758b6a65d9c32330466d))
* **refresh:** Review step waits for its batch applies, blocks re-clicks, and reports the result ([#1173](https://github.com/mbryantms/folio/issues/1173)) ([c943d7d](https://github.com/mbryantms/folio/commit/c943d7d609f088beb288e92a65ece34d7aa1c480))
* **scanner:** a rolled-back ingest batch leaves the folder dirty and reports the failure ([#1168](https://github.com/mbryantms/folio/issues/1168)) ([d578207](https://github.com/mbryantms/folio/commit/d5782071051d435384d55c742326ebd8d8843eb2))
* **scanner:** an unreadable folder is unknown, not absent — never authorises removal ([#1167](https://github.com/mbryantms/folio/issues/1167)) ([f99ec1c](https://github.com/mbryantms/folio/commit/f99ec1c8fcf4979d0a6425cca4e29e4083c590d0))


### Changed

* **archive:** cold zip_lru opens run on the blocking pool, single-flight per issue ([#1175](https://github.com/mbryantms/folio/issues/1175)) ([2a153e7](https://github.com/mbryantms/folio/commit/2a153e72308d8098fb59f70fb61c51c01601702c))
* **db:** reverse-FK indexes for collection_entries, progress_records, user_ratings, issues.superseded_by, character.first_appearance ([#1174](https://github.com/mbryantms/folio/issues/1174)) ([983578e](https://github.com/mbryantms/folio/commit/983578e7a1039dad617d7aca7850eb79575dfe2e))
* **rails:** ACL before LIMIT in Continue Reading / On Deck + unfinished-progress index (post-audit T3.5) ([#1170](https://github.com/mbryantms/folio/issues/1170)) ([18bd753](https://github.com/mbryantms/folio/commit/18bd7538a6a2661248bc1e9a25f65e2e391e4b91))
* **reader:** prefetch keeps the warms still inside the window on a page turn ([#1176](https://github.com/mbryantms/folio/issues/1176)) ([c10efdd](https://github.com/mbryantms/folio/commit/c10efddf13e0dfb4a163476372dfd4ac87e8d878))
* **scanner:** open batch transactions after archive work; stop the phase-3 loop from stalling its folders ([#1172](https://github.com/mbryantms/folio/issues/1172)) ([74fa623](https://github.com/mbryantms/folio/commit/74fa62370b13176dc8ff7d744b20b7ce7e000589))
* **thumbs:** encode page strips in bounded batches; gate variant renders like inline thumbs ([#1177](https://github.com/mbryantms/folio/issues/1177)) ([41e5a10](https://github.com/mbryantms/folio/commit/41e5a10d3f5a26dbac263e7c2d6997d974af5785))


### Dependencies

* update dependency @tanstack/react-query to v5.104.2 ([#1166](https://github.com/mbryantms/folio/issues/1166)) ([a29f915](https://github.com/mbryantms/folio/commit/a29f915b5363c70499df908556083f7eb477aa14))
* update dependency @tanstack/react-virtual to v3.14.15 ([#1162](https://github.com/mbryantms/folio/issues/1162)) ([705ac6b](https://github.com/mbryantms/folio/commit/705ac6b7ca4c8582dc33f665d4b4ed40bd92fe5b))
* update dependency react-hook-form to v7.90.0 ([#1161](https://github.com/mbryantms/folio/issues/1161)) ([9525e77](https://github.com/mbryantms/folio/commit/9525e773606a6d0c71a35f34480bcba63b1dc156))
* update dependency zod to v4.6.6 ([#1164](https://github.com/mbryantms/folio/issues/1164)) ([6cfeee5](https://github.com/mbryantms/folio/commit/6cfeee59075e1704b6de596da45c971e5010dcaa))
* update radix-ui ([#1179](https://github.com/mbryantms/folio/issues/1179)) ([3e32681](https://github.com/mbryantms/folio/commit/3e326817f293fabf7aa5d87c9e9c72dcd1adf3b1))
* update rust crate sevenz-rust2 to 0.24 ([#1160](https://github.com/mbryantms/folio/issues/1160)) ([cd37d29](https://github.com/mbryantms/folio/commit/cd37d29d2fc11fd7f2038ae8e6607f3cdc89f1ff))

## [0.56.2](https://github.com/mbryantms/folio/compare/v0.56.1...v0.56.2) (2026-10-14)


### Fixed

* **coverage:** bridge GCD / ComicVine from the linked Metron rows once Metron is accepted ([#1158](https://github.com/mbryantms/folio/issues/1158)) ([59c682b](https://github.com/mbryantms/folio/commit/59c682be3c8f7de5644ea723fbc3f4d20dfe8e56))

## [0.56.1](https://github.com/mbryantms/folio/compare/v0.56.0...v0.56.1) (2026-10-14)


### Fixed

* **coverage:** an undated local issue refuses a provider date decades before the series' start ([#1156](https://github.com/mbryantms/folio/issues/1156)) ([fc4ece9](https://github.com/mbryantms/folio/commit/fc4ece987b2c75c4d25fab77633fae16b8c63118))

## [0.56.0](https://github.com/mbryantms/folio/compare/v0.55.0...v0.56.0) (2026-10-13)


### Added

* **coverage:** find a provider's one-issue 'Part N' series and link each issue by id ([#1154](https://github.com/mbryantms/folio/issues/1154)) ([b888143](https://github.com/mbryantms/folio/commit/b888143f7767440d81362154eecc6e00b0ccda57))

## [0.55.0](https://github.com/mbryantms/folio/compare/v0.54.1...v0.55.0) (2026-10-13)


### Added

* **metadata:** local database plumbing — operator-supplied GCD / Local ComicVine SQLite files, modes, probe and admin card (M1) ([#1147](https://github.com/mbryantms/folio/issues/1147)) ([023cc25](https://github.com/mbryantms/folio/commit/023cc25c44d2bdbfe26a12e5796e16ef7c0f9146))


### Fixed

* **ui:** toasts move to the top on phones; CBL history Refresh button no longer squished ([#1152](https://github.com/mbryantms/folio/issues/1152)) ([d928710](https://github.com/mbryantms/folio/commit/d928710ea411cc27cde769d08259188ecbfaffcb))


### Dependencies

* lock file maintenance ([#1140](https://github.com/mbryantms/folio/issues/1140)) ([13f4122](https://github.com/mbryantms/folio/commit/13f41229f0704ebc46fb662f4f33521924a842d3))
* lock file maintenance ([#1141](https://github.com/mbryantms/folio/issues/1141)) ([8deb0a7](https://github.com/mbryantms/folio/commit/8deb0a7c895e29dd8fd62de332c57c99eb01cc8d))
* lock file maintenance ([#1143](https://github.com/mbryantms/folio/issues/1143)) ([5286cd3](https://github.com/mbryantms/folio/commit/5286cd3bd823628818d5dc32e0409d2f6b4e71f7))
* lock file maintenance ([#1145](https://github.com/mbryantms/folio/issues/1145)) ([0b3e3ae](https://github.com/mbryantms/folio/commit/0b3e3ae48cb9272f97c3d6b914af90a41bd9cf4b))
* update dependency @tanstack/react-table to v9.2.8 ([#1137](https://github.com/mbryantms/folio/issues/1137)) ([789f6bc](https://github.com/mbryantms/folio/commit/789f6bcaa8eafc53af37c523b001715fb6be96f5))
* update dependency @types/node to v24.19.2 ([#1150](https://github.com/mbryantms/folio/issues/1150)) ([82f11bb](https://github.com/mbryantms/folio/commit/82f11bbf1ddc2220c22dab86698dea03b7319e26))
* update dependency lucide-react to v1.54.0 ([#1144](https://github.com/mbryantms/folio/issues/1144)) ([dd3e452](https://github.com/mbryantms/folio/commit/dd3e4524e71a47ef7c82ab53f2bd07d54303c6c0))
* update dependency lucide-react to v1.55.0 ([#1151](https://github.com/mbryantms/folio/issues/1151)) ([2020836](https://github.com/mbryantms/folio/commit/202083666011e96e8ac26f0b6faabd958beec280))
* update dependency pnpm to v12.11.0 ([#1146](https://github.com/mbryantms/folio/issues/1146)) ([82767f0](https://github.com/mbryantms/folio/commit/82767f051f9d682a53be61cc0a3d34e127c151a9))
* update dependency pnpm to v12.11.1 ([#1148](https://github.com/mbryantms/folio/issues/1148)) ([8731450](https://github.com/mbryantms/folio/commit/873145030cb611314b27b6557fd8a1b85163b41f))
* update dependency pnpm to v12.11.2 ([#1149](https://github.com/mbryantms/folio/issues/1149)) ([ccefab6](https://github.com/mbryantms/folio/commit/ccefab6a95f87af79ba4ad30671f2a5d9b95b7ac))
* update web-dev-tooling (weekly) ([#1139](https://github.com/mbryantms/folio/issues/1139)) ([74a8fc9](https://github.com/mbryantms/folio/commit/74a8fc99268ef4ad2036ab4bfa9b9d3cd785c6bc))
* zip 8 → 9 (replaces [#1142](https://github.com/mbryantms/folio/issues/1142)) ([#1153](https://github.com/mbryantms/folio/issues/1153)) ([22301af](https://github.com/mbryantms/folio/commit/22301af9ae48efb7db0bab4a7d5785af5a2df754))

## [0.54.1](https://github.com/mbryantms/folio/compare/v0.54.0...v0.54.1) (2026-10-11)


### Fixed

* **ui:** card grids overflow the phone viewport around long names (Settings › Views › Reading lists) ([#1136](https://github.com/mbryantms/folio/issues/1136)) ([63bda2f](https://github.com/mbryantms/folio/commit/63bda2f2dba25c8319006423b0cb78090ff09070))


### Dependencies

* update actions/setup-node digest to 949feb2 ([#1132](https://github.com/mbryantms/folio/issues/1132)) ([48c8c81](https://github.com/mbryantms/folio/commit/48c8c81cff7d22986468d5dd197a2965b2b73adf))
* update dependency cronstrue to v3.31.0 ([#1135](https://github.com/mbryantms/folio/issues/1135)) ([cbef0f6](https://github.com/mbryantms/folio/commit/cbef0f6f1a580262d59d26694c5cd3f08ac136f8))
* update dependency lucide-react to v1.53.0 ([#1134](https://github.com/mbryantms/folio/issues/1134)) ([6f9f1b9](https://github.com/mbryantms/folio/commit/6f9f1b96dc98dda7f29f2655b34ad68344f9deaa))

## [0.54.0](https://github.com/mbryantms/folio/compare/v0.53.1...v0.54.0) (2026-10-11)


### Added

* **admin:** cancel metadata work — queue clear target, per-batch cancel, handlers skip cancelled runs ([#1126](https://github.com/mbryantms/folio/issues/1126)) ([dee4e81](https://github.com/mbryantms/folio/commit/dee4e81a798011ba36c5dc1789779fdcaf995632))
* **entities:** provider-filled profiles + library insights on character/team/location/arc pages ([#1131](https://github.com/mbryantms/folio/issues/1131)) ([363b59f](https://github.com/mbryantms/folio/commit/363b59fb220b88b34d7ff9c1d7f05ea007cff72c))
* **search:** characters, teams, locations and story arcs in global search; /locations landing pages ([#1130](https://github.com/mbryantms/folio/issues/1130)) ([e588dc2](https://github.com/mbryantms/folio/commit/e588dc2f14dd822cc26ac300010444dd2aabac74))


### Fixed

* **ui:** overlay sweep — CBL view menu off-screen on iPad, scrolling sheets and capped dialogs, themed scrollbars ([#1128](https://github.com/mbryantms/folio/issues/1128)) ([5d9c4b5](https://github.com/mbryantms/folio/commit/5d9c4b570609e1dc2e0da32394b921f10ab49d41))


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.79 ([#1125](https://github.com/mbryantms/folio/issues/1125)) ([af968fc](https://github.com/mbryantms/folio/commit/af968fc115dbf960a381b3a3b138a8dd0968a58a))
* update docker/dockerfile docker tag to v1.28 ([#1129](https://github.com/mbryantms/folio/issues/1129)) ([4eac16d](https://github.com/mbryantms/folio/commit/4eac16dc10a9481b13753d92c9b0d363d2c97457))

## [0.53.1](https://github.com/mbryantms/folio/compare/v0.53.0...v0.53.1) (2026-10-10)


### Fixed

* **admin:** metadata gap links open the library grid, not the home page ([#1124](https://github.com/mbryantms/folio/issues/1124)) ([61b6dce](https://github.com/mbryantms/folio/commit/61b6dceb8f79a924e9250783e0f6586f9bd380ac))


### Dependencies

* update dependency @playwright/test to v1.64.0 ([#1122](https://github.com/mbryantms/folio/issues/1122)) ([d2eea46](https://github.com/mbryantms/folio/commit/d2eea467966b30cd2d508e8a46072b5e5f6c0310))

## [0.53.0](https://github.com/mbryantms/folio/compare/v0.52.1...v0.53.0) (2026-10-10)


### Added

* **admin:** Coverage tab on /admin/metadata — identifier and completeness coverage of the whole library ([#1118](https://github.com/mbryantms/folio/issues/1118)) ([aef7b2e](https://github.com/mbryantms/folio/commit/aef7b2e13d5c7a7f5b5f6bdb1b95544007824a7e))
* **metadata:** read provider ids from tagger notes; promote series ids from applied issues; repair existing rows ([#1120](https://github.com/mbryantms/folio/issues/1120)) ([817d6f9](https://github.com/mbryantms/folio/commit/817d6f99b3a4c62535ae4785ebebeaf7cc3c38a8))
* **series:** Metadata tab — ids, provider mapping, fetch actions and a per-issue audit list; Collection becomes a health view ([#1119](https://github.com/mbryantms/folio/issues/1119)) ([dbc830f](https://github.com/mbryantms/folio/commit/dbc830f8ae8fe137514979f749cda1265bdf6eb1))

## [0.52.1](https://github.com/mbryantms/folio/compare/v0.52.0...v0.52.1) (2026-10-10)


### Fixed

* **metadata:** specials keep their own series through apply and search; ComicVine by-name search works ([#1116](https://github.com/mbryantms/folio/issues/1116)) ([1c95f69](https://github.com/mbryantms/folio/commit/1c95f69b97d4c56c5943b0556dc3b50f1950d8e5))

## [0.52.0](https://github.com/mbryantms/folio/compare/v0.51.0...v0.52.0) (2026-10-10)


### Added

* **admin:** label the issues, series and libraries behind failed jobs and archive operations ([#1112](https://github.com/mbryantms/folio/issues/1112)) ([022fcea](https://github.com/mbryantms/folio/commit/022fceaff4e20c6011a613f748e108a502a4fec2))
* **library:** provider_match series filter; the dashboard's Unmatched tile links to it ([#1114](https://github.com/mbryantms/folio/issues/1114)) ([c92431a](https://github.com/mbryantms/folio/commit/c92431a9c387199ed2bd3d469928589f445c12ed))


### Fixed

* **metadata:** ComicVine quota per resource, shared 1 req/s cap, drain buckets on 429 ([#1115](https://github.com/mbryantms/folio/issues/1115)) ([8d641a0](https://github.com/mbryantms/folio/commit/8d641a0db8812dfe721a36ef3c9876a3cc00323a))
* **metadata:** search a special's own provider series, not the parent run ([#1113](https://github.com/mbryantms/folio/issues/1113)) ([3a68bdf](https://github.com/mbryantms/folio/commit/3a68bdf5cefff6174f17ecde521b1d5ff0fe9570))


### Dependencies

* update actions/download-artifact action to v8.0.2 ([#1109](https://github.com/mbryantms/folio/issues/1109)) ([6a33995](https://github.com/mbryantms/folio/commit/6a33995e0141e91ea8e1c1c09ace0df29636a87c))
* update actions/upload-artifact action to v7.0.2 ([#1110](https://github.com/mbryantms/folio/issues/1110)) ([9a92b5a](https://github.com/mbryantms/folio/commit/9a92b5ae3ed2030ff76bb36c95b33c4dba268fe3))

## [0.51.0](https://github.com/mbryantms/folio/compare/v0.50.0...v0.51.0) (2026-10-10)


### Added

* **metadata:** make the 200-issue series batch cap visible and resumable ([#1108](https://github.com/mbryantms/folio/issues/1108)) ([ce8273a](https://github.com/mbryantms/folio/commit/ce8273afd359aa7b2acd33dcce3c7bf2ae7251e3))
* **refresh:** run coverage before the series match; confirm the series from what coverage found ([#1106](https://github.com/mbryantms/folio/issues/1106)) ([2b25079](https://github.com/mbryantms/folio/commit/2b250799f98f0b7574e0bfb62935b47e1adbc881))


### Fixed

* **metadata:** keep an archive's own &lt;Series&gt; when it names another series; post-match coverage analyses every provider ([#1105](https://github.com/mbryantms/folio/issues/1105)) ([53fe5cd](https://github.com/mbryantms/folio/commit/53fe5cd6b289643b9ff1e97b1ed0166c0cc69f6b))

## [0.50.0](https://github.com/mbryantms/folio/compare/v0.49.2...v0.50.0) (2026-10-09)


### Added

* **coverage:** search providers for the series names the folder's own files carry ([#1103](https://github.com/mbryantms/folio/issues/1103)) ([48dc6a1](https://github.com/mbryantms/folio/commit/48dc6a1ba9d7b14caacbfa6e46a41d82f805a920))


### Fixed

* **parsers:** Mylar's CVDB&lt;id&gt; genre marker is an identifier, not a genre ([#1102](https://github.com/mbryantms/folio/issues/1102)) ([1f1f208](https://github.com/mbryantms/folio/commit/1f1f20832bff3e7f4c730ff36b60ebc72ee748fa))


### Dependencies

* update dependency cronstrue to v3.30.0 ([#1098](https://github.com/mbryantms/folio/issues/1098)) ([56046e2](https://github.com/mbryantms/folio/commit/56046e285376a4661e3d10151272f35d30217353))
* update dependency eslint to v10 ([#377](https://github.com/mbryantms/folio/issues/377)) ([2aa4ce4](https://github.com/mbryantms/folio/commit/2aa4ce441827b573f48d070479032106a9725afa))
* update dependency next to v16.4.0 ([#1101](https://github.com/mbryantms/folio/issues/1101)) ([0e5bf92](https://github.com/mbryantms/folio/commit/0e5bf92cc33a42586696d561ca4ff9a1c7d550d7))
* update dependency pnpm to v12.10.1 ([#1096](https://github.com/mbryantms/folio/issues/1096)) ([608aa9b](https://github.com/mbryantms/folio/commit/608aa9b0ee0b8398430604cd1b7ea8a0c8f8f5bf))
* update nextjs monorepo to v16.4.0 ([#1100](https://github.com/mbryantms/folio/issues/1100)) ([83c1ae9](https://github.com/mbryantms/folio/commit/83c1ae9f08d9d40b3ad465c38f0fd2783590aae3))
* update rust crate zeroize to v1.9.1 ([#1097](https://github.com/mbryantms/folio/issues/1097)) ([9da9cb3](https://github.com/mbryantms/folio/commit/9da9cb3704bb53bb568b91bba728c17ea42a59a5))


### Build & CI

* stop depending on anonymous Docker Hub pulls ([#1104](https://github.com/mbryantms/folio/issues/1104)) ([f8df503](https://github.com/mbryantms/folio/commit/f8df50360673a5c522f3fbf95fd375f227e3a106))

## [0.49.2](https://github.com/mbryantms/folio/compare/v0.49.1...v0.49.2) (2026-10-09)


### Fixed

* **gcd:** drop a leading "The" from the series search term ([#1095](https://github.com/mbryantms/folio/issues/1095)) ([71b5387](https://github.com/mbryantms/folio/commit/71b538705809859fa2f3a430402b4724cadcb876))
* **scanner:** take a new series' start year from the folder and series.json, not the first archive ([#1094](https://github.com/mbryantms/folio/issues/1094)) ([7de67ec](https://github.com/mbryantms/folio/commit/7de67ec788f7d1616d53cea6aa10314cf4c0e29a))


### Dependencies

* update rust crate hyper to v1.12.0 ([#1092](https://github.com/mbryantms/folio/issues/1092)) ([0b95ac5](https://github.com/mbryantms/folio/commit/0b95ac5dac1076aba83d66e9959ac8b72769c049))
* update taiki-e/install-action digest to f7e5d7c ([#1091](https://github.com/mbryantms/folio/issues/1091)) ([ae6e0e8](https://github.com/mbryantms/folio/commit/ae6e0e86f344cf33fd41fe0d252a55409b8b236e))

## [0.49.1](https://github.com/mbryantms/folio/compare/v0.49.0...v0.49.1) (2026-10-09)


### Build & CI

* **release:** upload and attach the SBOM ourselves, idempotently ([#1089](https://github.com/mbryantms/folio/issues/1089)) ([c47b385](https://github.com/mbryantms/folio/commit/c47b38555ca68fca4c93c9f13c1454e264909b25))

## [0.49.0](https://github.com/mbryantms/folio/compare/v0.48.2...v0.49.0) (2026-10-09)


### Added

* **parsers:** read the year from (Month YYYY) and (YYYY-MM) filename groups ([#1088](https://github.com/mbryantms/folio/issues/1088)) ([0774cbb](https://github.com/mbryantms/folio/commit/0774cbb8abee0d8267439612bab943d7454a7343))
* **scanner:** recognise decorated bucket folders and more &lt;Format&gt; spellings ([#1087](https://github.com/mbryantms/folio/issues/1087)) ([8cf8e27](https://github.com/mbryantms/folio/commit/8cf8e27051440d16fa3fec4445063389389c8ba9))


### Fixed

* **reader:** keep next/prev navigation in the current issue's lane ([#1086](https://github.com/mbryantms/folio/issues/1086)) ([a1d5181](https://github.com/mbryantms/folio/commit/a1d5181738f69c2f85ee9d49260f8b8f9ba99a66))
* **series:** keep stunt numbers like [#1](https://github.com/mbryantms/folio/issues/1),000,000 off the collection run ([#1085](https://github.com/mbryantms/folio/issues/1085)) ([b89cc21](https://github.com/mbryantms/folio/commit/b89cc21a26acba94dbaecc20f9f01fc6967f06de))


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.78 ([#1079](https://github.com/mbryantms/folio/issues/1079)) ([02840a1](https://github.com/mbryantms/folio/commit/02840a1b7c45891ed9f4916f8d507ca77b05bd18))
* update dependency pnpm to v12.10.0 ([#1082](https://github.com/mbryantms/folio/issues/1082)) ([8100c3f](https://github.com/mbryantms/folio/commit/8100c3f4282a62a215899ea51c6696cd8cafa51d))
* update node.js to d6aa754 ([#1083](https://github.com/mbryantms/folio/issues/1083)) ([189633d](https://github.com/mbryantms/folio/commit/189633d3e671d23219bba9aee111667a599becbf))
* update radix-ui ([#1081](https://github.com/mbryantms/folio/issues/1081)) ([48e774f](https://github.com/mbryantms/folio/commit/48e774f89f3415dfcc03a3309ae3c0b58ad64046))
* update rust:1-slim-bookworm docker digest to 2c3a22f ([#1084](https://github.com/mbryantms/folio/issues/1084)) ([4a6d29e](https://github.com/mbryantms/folio/commit/4a6d29e91b3a9445db8cbc98d318230e64a1e086))

## [0.48.2](https://github.com/mbryantms/folio/compare/v0.48.1...v0.48.2) (2026-10-08)


### Fixed

* **scanner:** key the series-named-specials repair on the series folder, not its name ([#1078](https://github.com/mbryantms/folio/issues/1078)) ([9f3a546](https://github.com/mbryantms/folio/commit/9f3a546d7636f0d557097c2fbc381f583e18fb78))


### Dependencies

* update dependency @tanstack/react-table to v9.2.6 ([#1072](https://github.com/mbryantms/folio/issues/1072)) ([3f8d07a](https://github.com/mbryantms/folio/commit/3f8d07a81eac16a47bd779e53a0c8248a9c163c3))
* update dependency cronstrue to v3.28.0 ([#1074](https://github.com/mbryantms/folio/issues/1074)) ([7fe1e67](https://github.com/mbryantms/folio/commit/7fe1e67bf9281c65e0fa710664e24db1aee5b36d))
* update dependency cronstrue to v3.29.0 ([#1075](https://github.com/mbryantms/folio/issues/1075)) ([dd7fc2a](https://github.com/mbryantms/folio/commit/dd7fc2a18e75e6d97e992db2285345dc4f340d58))
* update dependency nanoid@&lt;3.3.19 to v3.3.20 ([#1077](https://github.com/mbryantms/folio/issues/1077)) ([ad8aad7](https://github.com/mbryantms/folio/commit/ad8aad7b57be1b69b1589795df81b309ae0c2e36))
* update dependency postcss@&lt;8.5.10 to v8.5.29 ([#1076](https://github.com/mbryantms/folio/issues/1076)) ([d905429](https://github.com/mbryantms/folio/commit/d9054299b45c7e779751a822b6e5b85636d0620c))

## [0.48.1](https://github.com/mbryantms/folio/compare/v0.48.0...v0.48.1) (2026-10-07)


### Fixed

* **scanner:** a series named for its marker ("X Annual") is the run, not specials ([#1070](https://github.com/mbryantms/folio/issues/1070)) ([8946ff3](https://github.com/mbryantms/folio/commit/8946ff3f61f5c3147b30b9e089c0d5c763b1ea85))

## [0.48.0](https://github.com/mbryantms/folio/compare/v0.47.0...v0.48.0) (2026-10-07)


### Added

* **metadata:** main-run issue counts, fuller refresh wizard, and clean file-tagged credits ([#1069](https://github.com/mbryantms/folio/issues/1069)) ([45afe5b](https://github.com/mbryantms/folio/commit/45afe5b5e84df6ca1b34f3f479b61a4684d2f077))


### Fixed

* **scanner:** read archives by sniffed container, not extension ([#1068](https://github.com/mbryantms/folio/issues/1068)) ([b2f9d9d](https://github.com/mbryantms/folio/commit/b2f9d9d71f5c0e68f0c546aa6d3ece9de0551284))


### Dependencies

* update dependency @tanstack/react-table to v9.2.5 ([#1065](https://github.com/mbryantms/folio/issues/1065)) ([4288bb4](https://github.com/mbryantms/folio/commit/4288bb454c6d5a39e8da6b08bf50cd17267ed7d4))
* update dependency lucide-react to v1.52.0 ([#1067](https://github.com/mbryantms/folio/issues/1067)) ([7e30900](https://github.com/mbryantms/folio/commit/7e30900daafa2998843ad51d4fed107ae76146da))
* update dependency pnpm to v12.9.1 ([#1063](https://github.com/mbryantms/folio/issues/1063)) ([d4aaa06](https://github.com/mbryantms/folio/commit/d4aaa064b5a2a6d8494b2c28f2142b308a48dd7b))
* update serwist monorepo to v9.5.13 ([#1066](https://github.com/mbryantms/folio/issues/1066)) ([b07cdde](https://github.com/mbryantms/folio/commit/b07cddec60926d46d72dc191a3eac7d7a87416bd))

## [0.47.0](https://github.com/mbryantms/folio/compare/v0.46.0...v0.47.0) (2026-10-06)


### Added

* **web:** drop the "User-set" label from external IDs and linked series ([#1061](https://github.com/mbryantms/folio/issues/1061)) ([620a595](https://github.com/mbryantms/folio/commit/620a595db52d8332e93b32f6657f7d78f056be5e))

## [0.46.0](https://github.com/mbryantms/folio/compare/v0.45.0...v0.46.0) (2026-10-06)


### Added

* **metadata:** junction tables feed the issue page and the CSV read-cache for every write path ([#1059](https://github.com/mbryantms/folio/issues/1059)) ([f49b56b](https://github.com/mbryantms/folio/commit/f49b56b933c998295db7dbb287089cb6650d3a12))

## [0.45.0](https://github.com/mbryantms/folio/compare/v0.44.0...v0.45.0) (2026-10-06)


### Added

* **series:** Specials & Extras as per-type sections served by the API ([#1055](https://github.com/mbryantms/folio/issues/1055)) ([090a3dd](https://github.com/mbryantms/folio/commit/090a3dd9c12a7215f2d800c739a2f04d428f004b))


### Fixed

* **metadata:** coverage analysis works on the main run only — tagged annuals / specials are excluded and reported ([#1054](https://github.com/mbryantms/folio/issues/1054)) ([2719269](https://github.com/mbryantms/folio/commit/2719269c1fcb91d52c2a5ae58f20790200b4b7c9))
* **scanner:** keep "Name, Jr." as one person in ComicInfo CSV fields, with a backfill for issues already split ([#1057](https://github.com/mbryantms/folio/issues/1057)) ([eff7cce](https://github.com/mbryantms/folio/commit/eff7cce770fa827b7a9287ae73b53dbed6315a97))


### Dependencies

* update dependency lucide-react to v1.51.0 ([#1053](https://github.com/mbryantms/folio/issues/1053)) ([28867f7](https://github.com/mbryantms/folio/commit/28867f7930de1570fba66008c7f3e9fd96dfa9a3))
* update node.js to eae779f ([#1051](https://github.com/mbryantms/folio/issues/1051)) ([23ef36f](https://github.com/mbryantms/folio/commit/23ef36fda05ce8d847ac1219520514cfbb4e0416))


### Build & CI

* build Rust test binaries without debuginfo and always free runner disk ([#1056](https://github.com/mbryantms/folio/issues/1056)) ([8575730](https://github.com/mbryantms/folio/commit/8575730fc2fe301083f631bc1d57abbce3e3eda6))

## [0.44.0](https://github.com/mbryantms/folio/compare/v0.43.0...v0.44.0) (2026-10-06)


### Added

* **metadata:** provider-complete search — park on any quota-denied provider, resume on the same run, flag partial matches ([#1049](https://github.com/mbryantms/folio/issues/1049)) ([80313c2](https://github.com/mbryantms/folio/commit/80313c20c2eefca5851c774aebb4ebcb2f870e43))


### Fixed

* **series:** series cover never comes from an annual or a [#0](https://github.com/mbryantms/folio/issues/0) prelude when the run has a real first issue ([#1050](https://github.com/mbryantms/folio/issues/1050)) ([def2980](https://github.com/mbryantms/folio/commit/def29800a30af748c96accf039394084fc5f6bce))


### Dependencies

* update dependency pnpm to v12.9.0 ([#1047](https://github.com/mbryantms/folio/issues/1047)) ([fa22aa8](https://github.com/mbryantms/folio/commit/fa22aa8d12a1c9899c372e0a5c9599c356e3167a))

## [0.43.0](https://github.com/mbryantms/folio/compare/v0.42.0...v0.43.0) (2026-10-05)


### Added

* **admin:** Background work page — one place for everything in flight ([#1040](https://github.com/mbryantms/folio/issues/1040)) ([de0c6c7](https://github.com/mbryantms/folio/commit/de0c6c743c0024fd96498cc3ce5cd2de8d9d1aa1))
* **admin:** thumbnail pace + ETA; scan-all batches show unfinished thumbnail work ([#1041](https://github.com/mbryantms/folio/issues/1041)) ([815d3b0](https://github.com/mbryantms/folio/commit/815d3b02fb0c2097d0b1891b0b6aa5cdf4988b16))


### Fixed

* **admin:** background-work counts include running jobs, queued scans and hash-only covers ([#1039](https://github.com/mbryantms/folio/issues/1039)) ([3bc0f56](https://github.com/mbryantms/folio/commit/3bc0f56b8b90689a528d9da4de0209ddd7164069))
* **admin:** close orphaned scan runs, show untracked tasks, group failure toasts ([#1042](https://github.com/mbryantms/folio/issues/1042)) ([9bb10bd](https://github.com/mbryantms/folio/commit/9bb10bd0941521728ef1c23512137d9434d4fb2c))
* **metadata:** Review tab batch list shows real status, not 'Running' for every batch ([#1044](https://github.com/mbryantms/folio/issues/1044)) ([31a5e7f](https://github.com/mbryantms/folio/commit/31a5e7f21c1148161be4363de30c28fae1412b5d))

## [0.42.0](https://github.com/mbryantms/folio/compare/v0.41.1...v0.42.0) (2026-10-05)


### Added

* **metadata:** collapse the coverage analysis once nothing is left to accept ([#1034](https://github.com/mbryantms/folio/issues/1034)) ([493580f](https://github.com/mbryantms/folio/commit/493580feeb908d6f81d2c933ed92a60ba739c517))


### Fixed

* **pwa:** keep #top-edge off the header search field ([#1036](https://github.com/mbryantms/folio/issues/1036)) ([a5de96b](https://github.com/mbryantms/folio/commit/a5de96bfb198a73bc0f1d9e495fbede6516f2146))


### Dependencies

* lock file maintenance ([#1030](https://github.com/mbryantms/folio/issues/1030)) ([838b56f](https://github.com/mbryantms/folio/commit/838b56f4ea4460889afce4333e25b8dbe12c1537))
* lock file maintenance ([#1032](https://github.com/mbryantms/folio/issues/1032)) ([57ab08c](https://github.com/mbryantms/folio/commit/57ab08cdc1b0dd9d78b65ac27f25fc86d8f1d23e))
* update dependency @tanstack/react-query to v5.104.1 ([#1033](https://github.com/mbryantms/folio/issues/1033)) ([1830bdd](https://github.com/mbryantms/folio/commit/1830bdd70d7f00e9ddadb4c538b988d135ac02c1))
* update dependency lucide-react to v1.50.0 ([#1038](https://github.com/mbryantms/folio/issues/1038)) ([a831ed4](https://github.com/mbryantms/folio/commit/a831ed49c315b5409bfc0dfa227c88c2ff5163f3))
* update dependency next-intl to v4.14.9 ([#1037](https://github.com/mbryantms/folio/issues/1037)) ([682c378](https://github.com/mbryantms/folio/commit/682c37816a7810d2083e6e409d245f4d59c59180))
* update web-dev-tooling (weekly) ([#1029](https://github.com/mbryantms/folio/issues/1029)) ([76800d2](https://github.com/mbryantms/folio/commit/76800d2b19dc370408f1369f5072bc6ac59e66e5))


### Build & CI

* pin the oasdiff CLI so the breaking-change check doesn't hit the GitHub API ([#1035](https://github.com/mbryantms/folio/issues/1035)) ([0fac5c7](https://github.com/mbryantms/folio/commit/0fac5c7c94a1bdafd5ac4ed09d7a098d85b66142))

## [0.41.1](https://github.com/mbryantms/folio/compare/v0.41.0...v0.41.1) (2026-10-05)


### Fixed

* **pwa:** one persistent top-edge element so iPadOS never re-samples a different bar ([#1026](https://github.com/mbryantms/folio/issues/1026)) ([c9c78e9](https://github.com/mbryantms/folio/commit/c9c78e99b138bb58f4ecd515ba04c802ef377b28))

## [0.41.0](https://github.com/mbryantms/folio/compare/v0.40.1...v0.41.0) (2026-10-05)


### Added

* **web:** /pwa-lab probe — height ladder for the top-edge bar, above the backstop ([#1024](https://github.com/mbryantms/folio/issues/1024)) ([32f62e6](https://github.com/mbryantms/folio/commit/32f62e6dcba70e7e036f8438127ab9e31c58c037))

## [0.40.1](https://github.com/mbryantms/folio/compare/v0.40.0...v0.40.1) (2026-10-05)


### Fixed

* **pwa:** permanent top-edge bar so iPadOS never sees "no bar" and latches into content blur ([#1022](https://github.com/mbryantms/folio/issues/1022)) ([338a1be](https://github.com/mbryantms/folio/commit/338a1be6afba3bddffca0c38aabe640f4a7ddfa4))

## [0.40.0](https://github.com/mbryantms/folio/compare/v0.39.2...v0.40.0) (2026-10-05)


### Added

* **web:** /pwa-lab probe — isolate head churn from "no top bar" moments ([#1021](https://github.com/mbryantms/folio/issues/1021)) ([6703b2b](https://github.com/mbryantms/folio/commit/6703b2b31c4ea7affac05d2796a58d7743c75049))


### Dependencies

* update dependency @types/node to v24.19.1 ([#1019](https://github.com/mbryantms/folio/issues/1019)) ([7217e60](https://github.com/mbryantms/folio/commit/7217e602c8c416ad7dc68106d36eb0f019ae630d))

## [0.39.2](https://github.com/mbryantms/folio/compare/v0.39.1...v0.39.2) (2026-10-04)


### Fixed

* **pwa:** render the Apple PWA + theme-color metas statically so navigation never rewrites them ([#1016](https://github.com/mbryantms/folio/issues/1016)) ([8074f0d](https://github.com/mbryantms/folio/commit/8074f0df9224b971fcd1223e005d379bdf6d22bc))
* **reader:** phone-width chrome — no wrapping page counter, actions collapse into a More menu ([#1017](https://github.com/mbryantms/folio/issues/1017)) ([e37d961](https://github.com/mbryantms/folio/commit/e37d961972dae17b7ecf7c1ce815bb0f74e87a07))

## [0.39.1](https://github.com/mbryantms/folio/compare/v0.39.0...v0.39.1) (2026-10-04)


### Fixed

* **pwa:** the reader no longer rewrites theme-color / color-scheme on navigation ([#1014](https://github.com/mbryantms/folio/issues/1014)) ([110687a](https://github.com/mbryantms/folio/commit/110687ab43f508787e47e360fdfa3110061b1253))

## [0.39.0](https://github.com/mbryantms/folio/compare/v0.38.0...v0.39.0) (2026-10-04)


### Added

* **web:** /pwa-test/4–7 — isolate the manifest as the status-bar fade trigger ([#1011](https://github.com/mbryantms/folio/issues/1011)) ([810e03a](https://github.com/mbryantms/folio/commit/810e03aa1960bddb86de6980f052cbed70a15966))

## [0.38.0](https://github.com/mbryantms/folio/compare/v0.37.0...v0.38.0) (2026-10-04)


### Added

* **web:** /pwa-test/{1,2,3} — which head tags give an opaque status bar ([#1009](https://github.com/mbryantms/folio/issues/1009)) ([1cd2613](https://github.com/mbryantms/folio/commit/1cd2613716253217dabd0982b0d79aad313e7946))

## [0.37.0](https://github.com/mbryantms/folio/compare/v0.36.0...v0.37.0) (2026-10-04)


### Added

* **web:** temporary PWA lab link on /admin/server (the installed app has no address bar) ([#1006](https://github.com/mbryantms/folio/issues/1006)) ([734a9ab](https://github.com/mbryantms/folio/commit/734a9ab8dd7478b7c41c875a103a9df0a9cc7f4a))

## [0.36.0](https://github.com/mbryantms/folio/compare/v0.35.2...v0.36.0) (2026-10-04)


### Added

* **web:** /pwa-lab — test pages for the iOS/iPadOS status-bar fade ([#1004](https://github.com/mbryantms/folio/issues/1004)) ([80e8cef](https://github.com/mbryantms/folio/commit/80e8cef9764b7e28538de5f5b5d81faf331fbcde))

## [0.35.2](https://github.com/mbryantms/folio/compare/v0.35.1...v0.35.2) (2026-10-04)


### Fixed

* **pwa:** keep top bars clear of the iOS/iPadOS 26 edge-blur ramp in the installed app ([#999](https://github.com/mbryantms/folio/issues/999)) ([9d5de7f](https://github.com/mbryantms/folio/commit/9d5de7f9c49366e8939ff019d2869d8f16287624))


### Build & CI

* Docker layer cache to GHCR, images handed to the smoke test as artifacts (CI speed M3) ([#1002](https://github.com/mbryantms/folio/issues/1002)) ([8a5c690](https://github.com/mbryantms/folio/commit/8a5c690aaa5d7ed7c6bd8f7b0a05b82643e8e86f))
* run the image build alongside the tests and stop compiling deps twice (CI speed M1) ([#997](https://github.com/mbryantms/folio/issues/997)) ([85ae2e0](https://github.com/mbryantms/folio/commit/85ae2e0c71dc3ce46d06a53ec02849563ca59908))
* shard the Rust test suite four ways (CI speed M5) ([#1001](https://github.com/mbryantms/folio/issues/1001)) ([3777f03](https://github.com/mbryantms/folio/commit/3777f037cb6eb81cff948b9368455bc86b83c824))

## [0.35.1](https://github.com/mbryantms/folio/compare/v0.35.0...v0.35.1) (2026-10-04)


### Fixed

* **pwa:** keep a WebKit-visible black bar above the reader in the installed app ([#995](https://github.com/mbryantms/folio/issues/995)) ([0c66d8d](https://github.com/mbryantms/folio/commit/0c66d8d9f62540c7daf30e682e9cbd7ff1c73e53))

## [0.35.0](https://github.com/mbryantms/folio/compare/v0.34.0...v0.35.0) (2026-10-04)


### Added

* **metadata:** guided refresh, coverage tie-ins and range hygiene ([#991](https://github.com/mbryantms/folio/issues/991)) ([baf11a1](https://github.com/mbryantms/folio/commit/baf11a1d69a256ce0abeff32345052c1f051e2ad))
* **metadata:** Match this series shows coverage and runs coverage after accept ([#989](https://github.com/mbryantms/folio/issues/989)) ([2d47402](https://github.com/mbryantms/folio/commit/2d47402e405cf77962efd277365d63d1d9b9b00c))


### Fixed

* **pwa:** every release ships a new service worker so the update prompt fires again ([#993](https://github.com/mbryantms/folio/issues/993)) ([40d3a39](https://github.com/mbryantms/folio/commit/40d3a39cdb9bb33f92441dd6847d8082233d7f63))
* **pwa:** opaque edge bars in the installed app so iOS 26 stops blurring over content ([#994](https://github.com/mbryantms/folio/issues/994)) ([a3f736f](https://github.com/mbryantms/folio/commit/a3f736f1a1bd80ea3d783162f535e2c06f580777))
* **thumbnails:** gatefold covers keep the middle third, landscape books keep the whole cover ([#992](https://github.com/mbryantms/folio/issues/992)) ([c9e3a06](https://github.com/mbryantms/folio/commit/c9e3a06b82f2d5030ad6e65508f74a774979caea))


### Dependencies

* update rust crate constant_time_eq to v0.6.1 ([#987](https://github.com/mbryantms/folio/issues/987)) ([abf644c](https://github.com/mbryantms/folio/commit/abf644cf33aef3de5ae85b7d6221ae8c2a5a7d31))
* update rust to v1.99.0 ([#985](https://github.com/mbryantms/folio/issues/985)) ([486cda2](https://github.com/mbryantms/folio/commit/486cda221da2dfb455206b919ba30f7ff80c7546))

## [0.34.0](https://github.com/mbryantms/folio/compare/v0.33.2...v0.34.0) (2026-10-04)


### Added

* **metadata:** All-issues batch uses series coverage for direct lookups ([#988](https://github.com/mbryantms/folio/issues/988)) ([5dbb501](https://github.com/mbryantms/folio/commit/5dbb501af8992319fbf8303b95a0ee750a5fe8ac))
* **metadata:** provider range detection uses GCD/Metron for every series ([#983](https://github.com/mbryantms/folio/issues/983)) ([e25dcf1](https://github.com/mbryantms/folio/commit/e25dcf1dc055d61a2e0bb8669d442bc629bf151c))
* **metadata:** provider-independent series coverage across ComicVine, Metron and GCD ([#984](https://github.com/mbryantms/folio/issues/984)) ([182a14a](https://github.com/mbryantms/folio/commit/182a14ae6b4b0b11affbfe0918f68ceb73c2fcb7))


### Fixed

* **metadata:** coverage handles GCD dual numbering and the Fantastic Four 1998–2012 run ([#986](https://github.com/mbryantms/folio/issues/986)) ([15f0b32](https://github.com/mbryantms/folio/commit/15f0b322f9fb221e45feab31d31cc53c0642947c))


### Dependencies

* update dependency @ai-sdk/provider-utils@&lt;4.0.34 to v4.0.57 ([#981](https://github.com/mbryantms/folio/issues/981)) ([eb86355](https://github.com/mbryantms/folio/commit/eb86355ac13d291993d68fae6872365cbbd94f0c))
* update dependency pnpm to v12.8.2 ([#982](https://github.com/mbryantms/folio/issues/982)) ([dafe8cf](https://github.com/mbryantms/folio/commit/dafe8cfe5f4ee2501036e2d5f7abde134d35dff8))
* update docker/dockerfile:1.27 docker digest to 4edf897 ([#979](https://github.com/mbryantms/folio/issues/979)) ([426a510](https://github.com/mbryantms/folio/commit/426a510c387e7b67f2ee5af12047fe29ee54ff71))

## [0.33.2](https://github.com/mbryantms/folio/compare/v0.33.1...v0.33.2) (2026-10-03)


### Fixed

* **metadata:** provider-applied fields reach the DB in writeback libraries ([#970](https://github.com/mbryantms/folio/issues/970)) ([6369ee2](https://github.com/mbryantms/folio/commit/6369ee2cba6eb90a9dcaad9fef5162ef16d8df46))
* **series:** show read progress in series card hover previews ([#971](https://github.com/mbryantms/folio/issues/971)) ([7738212](https://github.com/mbryantms/folio/commit/773821292425da802907ce88b690293ce6a7d2f5))


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.76 ([#975](https://github.com/mbryantms/folio/issues/975)) ([4807592](https://github.com/mbryantms/folio/commit/4807592099d555845145dc49af67bf819485bc34))
* update dependency next to v16.3.8 ([#978](https://github.com/mbryantms/folio/issues/978)) ([3624aec](https://github.com/mbryantms/folio/commit/3624aec526047670819aa4c75007274e17fde3ee))
* update nextjs monorepo to v16.3.8 ([#977](https://github.com/mbryantms/folio/issues/977)) ([2e1d52e](https://github.com/mbryantms/folio/commit/2e1d52e864ca1a888078d67ef0d5a260a0fb697f))

## [0.33.1](https://github.com/mbryantms/folio/compare/v0.33.0...v0.33.1) (2026-10-03)


### Changed

* batched collections bulk-add, paged admin runs, 50k M7 measurements (WP-8.3) ([#967](https://github.com/mbryantms/folio/issues/967)) ([8c13ea9](https://github.com/mbryantms/folio/commit/8c13ea9534fd9c25b10803531c313289333d1db0))

## [0.33.0](https://github.com/mbryantms/folio/compare/v0.32.0...v0.33.0) (2026-10-03)


### Added

* marker bulk restore, has_favorites, page_hash backfill, OPDS parity (WP-8.4) ([#964](https://github.com/mbryantms/folio/issues/964)) ([c56fd69](https://github.com/mbryantms/folio/commit/c56fd6973b902c98f8904e20f1721277f440c7d7))
* **relationships:** provider links and external targets (WP-7.8) ([#958](https://github.com/mbryantms/folio/issues/958)) ([3168eef](https://github.com/mbryantms/folio/commit/3168eef4420359f15e4e0f4fdb0b5f44a88b6c7d))
* **relationships:** Related tab, link editing, arc targets and same universe (WP-7.7) ([#957](https://github.com/mbryantms/folio/issues/957)) ([b38edc0](https://github.com/mbryantms/folio/commit/b38edc019d4c57e716b932a79d6d532fb4979141))
* **relationships:** relationship detectors (WP-7.6) ([#956](https://github.com/mbryantms/folio/issues/956)) ([2b19f8d](https://github.com/mbryantms/folio/commit/2b19f8d09fbb3923f0f26f5e9b3625d1e8dc4d7c))
* **relationships:** relationship taxonomy, arc targets and scoped links (WP-7.5) ([#955](https://github.com/mbryantms/folio/issues/955)) ([e90dfd2](https://github.com/mbryantms/folio/commit/e90dfd20c10471b2df287a3b35262612f9288712))
* **relationships:** series relationship schema, API, and manual editing (WP-7.1) ([#946](https://github.com/mbryantms/folio/issues/946)) ([d7345a7](https://github.com/mbryantms/folio/commit/d7345a76db10684f1522d4631d7e0c47bed8ca69))
* **relationships:** suggestion engine (WP-7.2) ([#948](https://github.com/mbryantms/folio/issues/948)) ([bf9775c](https://github.com/mbryantms/folio/commit/bf9775c86ae5b97dc46f6a6fb09f3ca1f0dd3fe4))
* **relationships:** suggestion review UI and bulk accept (WP-7.3) ([#949](https://github.com/mbryantms/folio/issues/949)) ([5b6e50b](https://github.com/mbryantms/folio/commit/5b6e50b68ad65b65c7745ddbcfd194101659af31))
* **relationships:** suggestion tuning — cross-library editions, stale reject, bulk kind, noise rules (WP-8.2) ([#963](https://github.com/mbryantms/folio/issues/963)) ([d29fb4e](https://github.com/mbryantms/folio/commit/d29fb4eebe3126ef441f562e50adcec5f84c8ab7))
* **series:** explainable similar series (WP-7.4) ([#947](https://github.com/mbryantms/folio/issues/947)) ([18dacf7](https://github.com/mbryantms/folio/commit/18dacf7635a3ec6557632eb396a2dafbb3ff4d0c))


### Fixed

* data correctness — credit roles, MetronInfo credits, L-2, /creators 404 (WP-8.1) ([#962](https://github.com/mbryantms/folio/issues/962)) ([a32e9c2](https://github.com/mbryantms/folio/commit/a32e9c2e877e12dce012664e9b98bf72154b8073))


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.75 ([#952](https://github.com/mbryantms/folio/issues/952)) ([d3c2e39](https://github.com/mbryantms/folio/commit/d3c2e39b62a542190f513887d1d306c5660959da))
* update dependency browserslist@&lt;4.28.9 to v4.29.3 ([#960](https://github.com/mbryantms/folio/issues/960)) ([8a3b884](https://github.com/mbryantms/folio/commit/8a3b88403030a276e99e87a6f9f078af86afca12))
* update dependency lucide-react to v1.49.0 ([#965](https://github.com/mbryantms/folio/issues/965)) ([db01f77](https://github.com/mbryantms/folio/commit/db01f77c25a26086e3c673ac6e27e56bbc43d693))
* update dependency next-intl to v4.14.8 ([#954](https://github.com/mbryantms/folio/issues/954)) ([b856a46](https://github.com/mbryantms/folio/commit/b856a46c52c583db9153ab16c842605aaa8067fb))
* update nextjs monorepo to v16.3.7 ([#951](https://github.com/mbryantms/folio/issues/951)) ([ce3fed5](https://github.com/mbryantms/folio/commit/ce3fed5a3a843889d5e31eb17dac00ea3c24c38c))
* update taiki-e/install-action digest to 83ac0ad ([#959](https://github.com/mbryantms/folio/issues/959)) ([7b15dd8](https://github.com/mbryantms/folio/commit/7b15dd819134fbefcf6da37f7a0b21ad17db1b69))

## [0.32.0](https://github.com/mbryantms/folio/compare/v0.31.0...v0.32.0) (2026-10-01)


### Added

* **metadata:** use the full GCD API (overview, identifiers, story data, graceful covers) ([#945](https://github.com/mbryantms/folio/issues/945)) ([abb2d5e](https://github.com/mbryantms/folio/commit/abb2d5ef48b0b35cc8490825a6fc7c8b9349f090))


### Dependencies

* update dependency @ai-sdk/provider-utils@&lt;4.0.34 to v4.0.56 ([#942](https://github.com/mbryantms/folio/issues/942)) ([44dde81](https://github.com/mbryantms/folio/commit/44dde8126a2291b457973454bbbb3bed23f4f403))
* update dependency pnpm to v12.8.1 ([#943](https://github.com/mbryantms/folio/issues/943)) ([2f9773f](https://github.com/mbryantms/folio/commit/2f9773f417654b839af954eec91e8564ccaac2b4))

## [0.31.0](https://github.com/mbryantms/folio/compare/v0.30.0...v0.31.0) (2026-10-01)


### Added

* **archive:** CB7 support via convert-on-scan (WP-6.5, arm64 deferred) ([#937](https://github.com/mbryantms/folio/issues/937)) ([5daf423](https://github.com/mbryantms/folio/commit/5daf42354b67dba1d384801839bdfa9e1221393d))
* **markers:** page-hash anchoring for markers and progress (WP-6.2) ([#938](https://github.com/mbryantms/folio/issues/938)) ([cac6bfa](https://github.com/mbryantms/folio/commit/cac6bfaf5fd984b2f48910db321acdadf48abadd))
* **metadata:** GCD provider (WP-6.1) ([#936](https://github.com/mbryantms/folio/issues/936)) ([d7f8458](https://github.com/mbryantms/folio/commit/d7f8458d318011ca8f55a77d3c76732a43f7cc00))


### Fixed

* **security:** residual security items (WP-6.3) ([#935](https://github.com/mbryantms/folio/issues/935)) ([7cdb0da](https://github.com/mbryantms/folio/commit/7cdb0da2d2f6dca3099a2da2abbc36f68b5393ce))


### Dependencies

* refresh distroless runtime digests (libssl3t64 deb13u3) ([#940](https://github.com/mbryantms/folio/issues/940)) ([4ffe315](https://github.com/mbryantms/folio/commit/4ffe315f0658b837b54ce9ce0aeebe11617da0f8)), closes [#907](https://github.com/mbryantms/folio/issues/907)

## [0.30.0](https://github.com/mbryantms/folio/compare/v0.29.1...v0.30.0) (2026-10-01)


### Added

* **sidebar:** fold Creators into the Browse entry ([#931](https://github.com/mbryantms/folio/issues/931)) ([cbf46e8](https://github.com/mbryantms/folio/commit/cbf46e873e6ff51833e0ea658234d32c9b1dfe8d))
* **web:** show the Your notes tab only when the item has notes ([#932](https://github.com/mbryantms/folio/issues/932)) ([04fe7e5](https://github.com/mbryantms/folio/commit/04fe7e538559e4d8b26a9893eedab99a65d7161e))


### Dependencies

* update dependency pnpm to v12.8.0 ([#927](https://github.com/mbryantms/folio/issues/927)) ([a78c774](https://github.com/mbryantms/folio/commit/a78c774285dc50816fca905b115df3b4222a5e76))

## [0.29.1](https://github.com/mbryantms/folio/compare/v0.29.0...v0.29.1) (2026-10-01)


### Fixed

* **web:** /browse crashed calling a client-module function from its server page ([#930](https://github.com/mbryantms/folio/issues/930)) ([567f333](https://github.com/mbryantms/folio/commit/567f33361ff29bc33031ffdf0afae1d8e303699f))


### Dependencies

* update dependency browserslist@&lt;4.28.9 to v4.29.2 ([#928](https://github.com/mbryantms/folio/issues/928)) ([5300d20](https://github.com/mbryantms/folio/commit/5300d20b0398656b431f46685346fd0aa67c0a9f))

## [0.29.0](https://github.com/mbryantms/folio/compare/v0.28.4...v0.29.0) (2026-10-01)


### ⚠ BREAKING CHANGES

* **acl:** `LibraryAccessGrantView.role` is removed from `GET /api/admin/users/{id}`; the grant view now carries `age_rating_max` instead.

### Added

* **acl:** enforce age-rating caps on every read surface + drop curator (WP-2.7) ([#890](https://github.com/mbryantms/folio/issues/890)) ([fcf4323](https://github.com/mbryantms/folio/commit/fcf43238537557b3b93bbd86979f9f97a1d7963e))
* **library:** daily hard-purge of confirmed-removed issues and emptied series (WP-3.5) ([#898](https://github.com/mbryantms/folio/issues/898)) ([a63a11d](https://github.com/mbryantms/folio/commit/a63a11df24f773a57e6d9a5d5d4ca6da37e97187))
* **library:** duplicates page with keep / soft-remove / edit, library-scoped dedupe (WP-3.3) ([#900](https://github.com/mbryantms/folio/issues/900)) ([0a2e616](https://github.com/mbryantms/folio/commit/0a2e616acd41123dcfe4ce125bb9ad9a0d878115))
* **library:** entity landing pages for characters, teams, arcs, publishers (WP-5.5) ([#920](https://github.com/mbryantms/folio/issues/920)) ([bd83f09](https://github.com/mbryantms/folio/commit/bd83f091530a01d6023767174bbd9cd42c86ba5a))
* **markers:** editable captured text, garde validation, write rate limit (WP-5.3) ([#925](https://github.com/mbryantms/folio/issues/925)) ([9c62a6e](https://github.com/mbryantms/folio/commit/9c62a6e6b547412d7df855c03c2569fce69951f8))
* **markers:** notes export (Markdown/JSON) + marker permalink (WP-5.1) ([#917](https://github.com/mbryantms/folio/issues/917)) ([61c2901](https://github.com/mbryantms/folio/commit/61c2901c534b720d56034f9929e39856b5ee54ec))
* **markers:** notes in context — series filter, Your notes tabs, reader drawer, DI-20 ACL (WP-5.2) ([#919](https://github.com/mbryantms/folio/issues/919)) ([f660dda](https://github.com/mbryantms/folio/commit/f660dda855e545459587059f2a006f3909d2ad60))
* **metadata:** format / series-type awareness in matching (WP-5.6) ([#918](https://github.com/mbryantms/folio/issues/918)) ([bf871f8](https://github.com/mbryantms/folio/commit/bf871f839af73be268ac22f381e287e8102792fe))
* **metadata:** hand edits reach the archive in writeback libraries ([#895](https://github.com/mbryantms/folio/issues/895)) ([f625cb0](https://github.com/mbryantms/folio/commit/f625cb0fd9b92274f36e899a72304c22f83d7cc1))
* **metadata:** match-query override, search-by-URL, year-gate escape (WP-2.8) ([#891](https://github.com/mbryantms/folio/issues/891)) ([d1637df](https://github.com/mbryantms/folio/commit/d1637df0749b015d9360f3862955b84c478612a8))
* **metadata:** provider resilience, Metron token auth, and budget bar (WP-2.9) ([#889](https://github.com/mbryantms/folio/issues/889)) ([89b7728](https://github.com/mbryantms/folio/commit/89b7728a55406d18479dfebe09ded0b1390c6549))
* **progress:** reading-run model for cross-device conflicts ([#882](https://github.com/mbryantms/folio/issues/882)) ([6c2ea36](https://github.com/mbryantms/folio/commit/6c2ea36bd6fbe955e6cbb4e295648d769490f496))
* **reader:** accessibility pass — page-text panel, OCR region proxies, skip links, axe in e2e (WP-4.8) ([#909](https://github.com/mbryantms/folio/issues/909)) ([cc4c28a](https://github.com/mbryantms/folio/commit/cc4c28a85d817ba1b07ff3f18a44fdb64219d45e))
* **reader:** M4 reader + PWA — polish, spread controls, progress outbox, offline download (WP-4.2/4.3/4.5/4.6) ([#911](https://github.com/mbryantms/folio/issues/911)) ([5e8b048](https://github.com/mbryantms/folio/commit/5e8b0480e521f96c78fb2b7cea163ab7881d32e7))
* **scanner:** file watcher with inotify, network-mount polling and scoped scans (WP-3.1) ([#902](https://github.com/mbryantms/folio/issues/902)) ([c565c15](https://github.com/mbryantms/folio/commit/c565c1523a5e93e6e314f47105659e7694e9efff))
* **scanner:** first-import lazy-hash mode (WP-3.2) ([#903](https://github.com/mbryantms/folio/issues/903)) ([9cb5ece](https://github.com/mbryantms/folio/commit/9cb5ece801651fad66948a924569c17785396da5))
* **scanner:** wire FolderNameMismatch, MixedSeriesInFolder, OrphanedSeriesJson; AmbiguousFolder skipped-subtree preview (WP-3.4) ([#897](https://github.com/mbryantms/folio/issues/897)) ([52048ee](https://github.com/mbryantms/folio/commit/52048eefc56110a8ff10c5c71f25b65eedd55082))
* **series:** editable identity fields, pinned against rescans and applies ([#886](https://github.com/mbryantms/folio/issues/886)) ([6c5969a](https://github.com/mbryantms/folio/commit/6c5969a23403ef830012be1ae558d3fdbc1a3aff))
* user-data export — GET /me/export + account settings button (WP-2.1) ([#887](https://github.com/mbryantms/folio/issues/887)) ([4d488dc](https://github.com/mbryantms/folio/commit/4d488dca548ce0c92f4a8827c160232be387aa1a))
* **views:** has_notes / has_bookmarks / has_highlights filters (WP-5.7) ([#923](https://github.com/mbryantms/folio/issues/923)) ([0886bfa](https://github.com/mbryantms/folio/commit/0886bfae530144adb04e21baea8fe1df00062540))
* **views:** issue-level smart views with is_empty ops (WP-5.4) ([#921](https://github.com/mbryantms/folio/issues/921)) ([b12b87b](https://github.com/mbryantms/folio/commit/b12b87b3328b6de92483f0c03ef9de56da7f91a4))
* **web:** generate PWA icons, splash screens and favicons from interim brand master (WP-4.7) ([#908](https://github.com/mbryantms/folio/issues/908)) ([af12309](https://github.com/mbryantms/folio/commit/af123090e304fc6d66fe3ad9a9201419b304a38e))


### Fixed

* **api:** keyset cursors skipped the lookahead row at every page boundary ([#924](https://github.com/mbryantms/folio/issues/924)) ([8b09441](https://github.com/mbryantms/folio/commit/8b09441648f12eab91128b358c97c6c485294b69))
* **archive-edit:** remap markers and reading progress when pages move ([#880](https://github.com/mbryantms/folio/issues/880)) ([0bb3f57](https://github.com/mbryantms/folio/commit/0bb3f57f9b786fba6d52a708376744672b0064c1))
* **metadata:** close the user-edit precedence holes (WP-1.1) ([#877](https://github.com/mbryantms/folio/issues/877)) ([9d73568](https://github.com/mbryantms/folio/commit/9d73568da3a4b63d6cd1a8e1afbd6ce7129112d7))
* **metadata:** scope cover-slot uniqueness to active rows; atomic cover replace ([#905](https://github.com/mbryantms/folio/issues/905)) ([15b3ad7](https://github.com/mbryantms/folio/commit/15b3ad77054ace024363e943ae6008eaa90cb42b))
* **reader:** stream CBT pages through the page-bytes path ([#878](https://github.com/mbryantms/folio/issues/878)) ([c10ba22](https://github.com/mbryantms/folio/commit/c10ba220877fc54727b39adbc6733157ee13063f))
* **scanner:** rescans never replace user- or provider-set values ([#888](https://github.com/mbryantms/folio/issues/888)) ([741892d](https://github.com/mbryantms/folio/commit/741892dca65e018ba34823839b1e9aee5cc2da85))
* **tests:** add the writeback-hardening columns to the age-rating cap issue literal ([#894](https://github.com/mbryantms/folio/issues/894)) ([7f8101a](https://github.com/mbryantms/folio/commit/7f8101aaa0fee288b2440993e0190a3514da78af))
* **web:** stop the rail icon picker clipping its scroll region and active ring ([#876](https://github.com/mbryantms/folio/issues/876)) ([a499d1e](https://github.com/mbryantms/folio/commit/a499d1ea91beaa50e888d3dbfa1a70a5cc80e80c))
* **writeback:** WP-2.6 writeback hardening (crash-safe swap, sidecar preservation, CBR/CBT, deferred provenance, drift, lock heartbeat) ([#892](https://github.com/mbryantms/folio/issues/892)) ([700109a](https://github.com/mbryantms/folio/commit/700109a3558c8c895f565934ea762b6b291adf08))


### Changed

* **api:** load baseline, list-query indexes and issue-card projections (WP-3.6) ([#904](https://github.com/mbryantms/folio/issues/904)) ([bd56edb](https://github.com/mbryantms/folio/commit/bd56edb5905c618e657abd9cb221316ebf489153))
* **reader:** code-split reader overlays, 191 → 117 KB first-load JS; gate 130 KB (WP-4.4) ([#913](https://github.com/mbryantms/folio/issues/913)) ([ab37be7](https://github.com/mbryantms/folio/commit/ab37be70afce4df64a86e617eae0424108958875))


### Dependencies

* update dependency @ai-sdk/provider-utils@&lt;4.0.34 to v4.0.55 ([#906](https://github.com/mbryantms/folio/issues/906)) ([44803bc](https://github.com/mbryantms/folio/commit/44803bcffcad74c3f563adc3c62f196c79507be5))
* update dependency @tanstack/react-query to v5.103.3 ([#873](https://github.com/mbryantms/folio/issues/873)) ([b3a9dd7](https://github.com/mbryantms/folio/commit/b3a9dd7e87c9e492334b6d8f9821901013d5b63e))
* update dependency @tanstack/react-query to v5.104.0 ([#875](https://github.com/mbryantms/folio/issues/875)) ([0c77643](https://github.com/mbryantms/folio/commit/0c77643a555e89f674da1c65bfec8396af35957b))
* update dependency @types/node to v24.19.0 ([#871](https://github.com/mbryantms/folio/issues/871)) ([404db89](https://github.com/mbryantms/folio/commit/404db891dc0ea91ceca64cd078e774c95b3601e2))
* update dependency pnpm to v12.7.0 ([#881](https://github.com/mbryantms/folio/issues/881)) ([8b4b570](https://github.com/mbryantms/folio/commit/8b4b5704b8d4454d7bb23c96cfc7ba301d68a561))
* update dependency react-hook-form to v7.89.0 ([#874](https://github.com/mbryantms/folio/issues/874)) ([24315ca](https://github.com/mbryantms/folio/commit/24315ca8603dab65e2ba2ecb089dc868784ec226))
* update dependency sharp to v0.35.5 ([#915](https://github.com/mbryantms/folio/issues/915)) ([84344b8](https://github.com/mbryantms/folio/commit/84344b8de3b4037f6f92133635d9fd630626d2c3))
* update dependency sharp@&lt;0.35.0 to v0.35.5 ([#916](https://github.com/mbryantms/folio/issues/916)) ([87b56bb](https://github.com/mbryantms/folio/commit/87b56bb04a9b24d6f87276ea3921f9505d153003))


### Build & CI

* **migrations:** down round-trip gate + thumbs byte budget and gauge (WP-3.8) ([#899](https://github.com/mbryantms/folio/issues/899)) ([8400038](https://github.com/mbryantms/folio/commit/84000385312915bd088e0587a81c6a8159d93ff1))

## [0.28.4](https://github.com/mbryantms/folio/compare/v0.28.3...v0.28.4) (2026-09-28)


### Dependencies

* bump utoipa to v6 and utoipa-axum to 0.3 together ([#864](https://github.com/mbryantms/folio/issues/864)) ([ccb736f](https://github.com/mbryantms/folio/commit/ccb736f29076a36b10e33110a4eb5d18f890ca94))
* lock file maintenance ([#866](https://github.com/mbryantms/folio/issues/866)) ([a25f8cd](https://github.com/mbryantms/folio/commit/a25f8cdcfe9ccb58840dc016ffb04855aa80450b))
* lock file maintenance ([#868](https://github.com/mbryantms/folio/issues/868)) ([30d3117](https://github.com/mbryantms/folio/commit/30d3117b8ea089c1aa0479f2bd3d3b0ce2a41dd3))
* lock file maintenance ([#870](https://github.com/mbryantms/folio/issues/870)) ([5dc2dcc](https://github.com/mbryantms/folio/commit/5dc2dcc9ab137f493f25ed588b7c062e53d90db1))
* update dependency @ai-sdk/provider-utils@&lt;4.0.34 to v4.0.53 ([#855](https://github.com/mbryantms/folio/issues/855)) ([f5ee8df](https://github.com/mbryantms/folio/commit/f5ee8dfc9ca2c876eb07524c0b6102e90a2de7b5))
* update dependency @ai-sdk/provider-utils@&lt;4.0.34 to v4.0.54 ([#857](https://github.com/mbryantms/folio/issues/857)) ([af56746](https://github.com/mbryantms/folio/commit/af567469212a7a91a200ffc4844a4fa5bc762954))
* update dependency @scalar/api-reference-react to v0.9.73 ([#860](https://github.com/mbryantms/folio/issues/860)) ([9276e1e](https://github.com/mbryantms/folio/commit/9276e1e766f7111786dfbbb9d33d42dc64b6c20a))
* update dependency browserslist@&lt;4.28.9 to v4.29.1 ([#861](https://github.com/mbryantms/folio/issues/861)) ([9e85538](https://github.com/mbryantms/folio/commit/9e85538afc585a903c4ff3603c5f1f11a036f1dd))
* update dependency lucide-react to v1.48.0 ([#858](https://github.com/mbryantms/folio/issues/858)) ([9423b70](https://github.com/mbryantms/folio/commit/9423b706c68221fd19847f60ce1e7286f61cf934))
* update dependency next-intl to v4.14.7 ([#859](https://github.com/mbryantms/folio/issues/859)) ([f5d8ba5](https://github.com/mbryantms/folio/commit/f5d8ba5bb0e18461d3d3cd2e55ed55a8653b02ba))
* update dependency pnpm to v12.6.0 ([#851](https://github.com/mbryantms/folio/issues/851)) ([1d1a407](https://github.com/mbryantms/folio/commit/1d1a407f3956a07fb72dd1643d7eff0984b6de4f))
* update dependency undici@&gt;=7.0.0 &lt;7.29.2 to v7.30.0 ([#867](https://github.com/mbryantms/folio/issues/867)) ([687cb83](https://github.com/mbryantms/folio/commit/687cb83a2f90069c7445ea9f67559e72ba2f9f40))
* update dependency vitest to v5.0.2 ([#869](https://github.com/mbryantms/folio/issues/869)) ([61e3648](https://github.com/mbryantms/folio/commit/61e364827d01d725b901974f3b3381b93cdf636d))
* update nextjs monorepo to v16.3.6 ([#849](https://github.com/mbryantms/folio/issues/849)) ([14d4dfe](https://github.com/mbryantms/folio/commit/14d4dfe76442e0c4772d2cff91a58b425b1ee44f))
* update redis:8-alpine docker digest to 3811787 ([#863](https://github.com/mbryantms/folio/issues/863)) ([9fef97a](https://github.com/mbryantms/folio/commit/9fef97a863eef28bb5207d9085aa4b0c957b1e8d))
* update rust crate hyper-util to v0.1.21 ([#862](https://github.com/mbryantms/folio/issues/862)) ([e473333](https://github.com/mbryantms/folio/commit/e473333f5496a688eef26e8e52a51ccb481cc3f0))
* update rust crate lru to v0.18.5 ([#854](https://github.com/mbryantms/folio/issues/854)) ([90c9a5c](https://github.com/mbryantms/folio/commit/90c9a5cdf6d83c8f1ff4827cbdfeb021e368178c))
* update rust crate thiserror to v2.0.21 ([#856](https://github.com/mbryantms/folio/issues/856)) ([a694b3b](https://github.com/mbryantms/folio/commit/a694b3b48d3af6a53919afbf7b5d4bf13f6af406))
* update web-dev-tooling (weekly) ([#865](https://github.com/mbryantms/folio/issues/865)) ([e145ae1](https://github.com/mbryantms/folio/commit/e145ae19d1feb52fa5b3b63d7b5a34adaa57c6e0))

## [0.28.3](https://github.com/mbryantms/folio/compare/v0.28.2...v0.28.3) (2026-09-25)


### Fixed

* **thumbnails:** skip soft-removed issues in the post-scan sweep ([#843](https://github.com/mbryantms/folio/issues/843)) ([56e2fe4](https://github.com/mbryantms/folio/commit/56e2fe459cf8cb3fbfde0b1a9409d8b767c1a7bd))


### Dependencies

* update dependency @ai-sdk/provider-utils@&lt;4.0.34 to v4.0.52 ([#847](https://github.com/mbryantms/folio/issues/847)) ([e2360b7](https://github.com/mbryantms/folio/commit/e2360b7d2dcf2d9c97a381054ad78b2f5071548e))
* update dependency @scalar/api-reference-react to v0.9.71 ([#845](https://github.com/mbryantms/folio/issues/845)) ([1fd43c3](https://github.com/mbryantms/folio/commit/1fd43c3807030e3329b8a86dd17bd5e656e3d8eb))
* update dependency @scalar/api-reference-react to v0.9.72 ([#848](https://github.com/mbryantms/folio/issues/848)) ([073fb71](https://github.com/mbryantms/folio/commit/073fb713cc63c647ef930c07b97a8fcfe3053ce5))
* update redis:8-alpine docker digest to ba6e394 ([#844](https://github.com/mbryantms/folio/issues/844)) ([21b7f5c](https://github.com/mbryantms/folio/commit/21b7f5c44d7526f0cd4a4d3e9c903b68206458e0))

## [0.28.2](https://github.com/mbryantms/folio/compare/v0.28.1...v0.28.2) (2026-09-24)


### Fixed

* **thumbnails:** crop wraparound covers to the front half ([#841](https://github.com/mbryantms/folio/issues/841)) ([50f9cd5](https://github.com/mbryantms/folio/commit/50f9cd5c9c41892b9d195c95e125211b6e37d749))


### Dependencies

* update dependency @tanstack/react-query to v5.103.2 ([#840](https://github.com/mbryantms/folio/issues/840)) ([b0b6495](https://github.com/mbryantms/folio/commit/b0b6495ee6e6e85733b937a90c6ac297d1f88277))
* update dependency next-intl to v4.14.6 ([#842](https://github.com/mbryantms/folio/issues/842)) ([794f292](https://github.com/mbryantms/folio/commit/794f29208daeb0686ecdbb0610e086a54de4ddb3))
* update postgres:18-alpine docker digest to 77f5851 ([#838](https://github.com/mbryantms/folio/issues/838)) ([09181ba](https://github.com/mbryantms/folio/commit/09181ba946589fd58a76a336742104dec48491ac))

## [0.28.1](https://github.com/mbryantms/folio/compare/v0.28.0...v0.28.1) (2026-09-22)


### Fixed

* **deps:** pin undici 7.x above the four high advisories (audit gate) ([#824](https://github.com/mbryantms/folio/issues/824)) ([9fb1b73](https://github.com/mbryantms/folio/commit/9fb1b7363e252cf0c7d10b4dbf405118eb5f30d2))
* **pwa:** stop the account boundary reloading the landing page on every sign-in ([#823](https://github.com/mbryantms/folio/issues/823)) ([089180c](https://github.com/mbryantms/folio/commit/089180c2c10f280fa2143c74f0401f528af9cbe5))


### Dependencies

* lock file maintenance ([#829](https://github.com/mbryantms/folio/issues/829)) ([0fc2307](https://github.com/mbryantms/folio/commit/0fc2307d04f573ab8bddc9182425d044acd29e87))
* update alpine:3 docker digest to 294b683 ([#833](https://github.com/mbryantms/folio/issues/833)) ([9b61ce4](https://github.com/mbryantms/folio/commit/9b61ce40ee58b6981b0a4c00b2eed3606c2f7104))
* update dependency @scalar/api-reference-react to v0.9.68 ([#821](https://github.com/mbryantms/folio/issues/821)) ([60050dd](https://github.com/mbryantms/folio/commit/60050dddb05f52adfe0c9d5110f38b3ae1d46648))
* update dependency @tanstack/react-query to v5.103.1 ([#818](https://github.com/mbryantms/folio/issues/818)) ([9a11c20](https://github.com/mbryantms/folio/commit/9a11c20ecd09c7141a537ece4ce9eee93ac6cc1a))
* update dependency @types/node to v24.13.5 ([#815](https://github.com/mbryantms/folio/issues/815)) ([59d1e37](https://github.com/mbryantms/folio/commit/59d1e37d53e54902820a192c4aa35fc454262afa))
* update dependency @types/node to v24.13.6 ([#835](https://github.com/mbryantms/folio/issues/835)) ([728d36f](https://github.com/mbryantms/folio/commit/728d36fba8f7c4b6fe64fc4ab92ff75be3b86f68))
* update dependency cronstrue to v3.27.0 ([#817](https://github.com/mbryantms/folio/issues/817)) ([56c8de2](https://github.com/mbryantms/folio/commit/56c8de219e8923d57be47b773183dd9d7b42add1))
* update dependency lucide-react to v1.47.0 ([#826](https://github.com/mbryantms/folio/issues/826)) ([11fa213](https://github.com/mbryantms/folio/commit/11fa213c629f978b1a69c6597884f1cef19e3779))
* update dependency pnpm to v12.5.0 ([#832](https://github.com/mbryantms/folio/issues/832)) ([69b128a](https://github.com/mbryantms/folio/commit/69b128a934535c0858530d142aff26b1b05593fb))
* update dependency pnpm to v12.5.1 ([#834](https://github.com/mbryantms/folio/issues/834)) ([6ade6f9](https://github.com/mbryantms/folio/commit/6ade6f9d025469fc21154cbb91b5afe999fb5204))
* update docker/setup-buildx-action digest to f87e599 ([#819](https://github.com/mbryantms/folio/issues/819)) ([d6e5ca4](https://github.com/mbryantms/folio/commit/d6e5ca4a13d41b206a44a16736f92ffff607930e))
* update node.js to 0e0ff40 ([#836](https://github.com/mbryantms/folio/issues/836)) ([1390693](https://github.com/mbryantms/folio/commit/1390693861574f66cd7d133697ad1cb3b95f1c8a))
* update redis:8-alpine docker digest to bd999b5 ([#827](https://github.com/mbryantms/folio/issues/827)) ([8a12c25](https://github.com/mbryantms/folio/commit/8a12c2535ca58134d843d4bb2071bf95999c37b2))
* update rust crate jsonwebtoken to v11.1.0 ([#820](https://github.com/mbryantms/folio/issues/820)) ([5804dad](https://github.com/mbryantms/folio/commit/5804dade4e0bbb03073b1c0a048cf7d27d89af9d))
* update rust crate syn to v3.0.6 ([#825](https://github.com/mbryantms/folio/issues/825)) ([abccb21](https://github.com/mbryantms/folio/commit/abccb21a9e46949d524b24b7a6916c51e8d2f72d))
* update rust:1.98-slim-bookworm docker digest to ff52144 ([#837](https://github.com/mbryantms/folio/issues/837)) ([a76e173](https://github.com/mbryantms/folio/commit/a76e173a04e00af406acfda3adf5cb67a37fb6f1))
* update web-dev-tooling (weekly) ([#828](https://github.com/mbryantms/folio/issues/828)) ([babc3ef](https://github.com/mbryantms/folio/commit/babc3efd3d6382b53326f195215955b8d378cb45))

## [0.28.0](https://github.com/mbryantms/folio/compare/v0.27.20...v0.28.0) (2026-09-18)


### Added

* **pwa:** harden caching and native app experience ([#814](https://github.com/mbryantms/folio/issues/814)) ([174807e](https://github.com/mbryantms/folio/commit/174807e82b07573315f8ab3310a58e230f0180ae))


### Dependencies

* update dependency @tanstack/react-virtual to v3.14.13 ([#807](https://github.com/mbryantms/folio/issues/807)) ([560edc3](https://github.com/mbryantms/folio/commit/560edc34d0c059232d3e99598d5e5d4801b18afb))
* update dependency brace-expansion@&gt;=2.0.0 &lt;2.1.4 to v2.1.6 ([#809](https://github.com/mbryantms/folio/issues/809)) ([e70b67a](https://github.com/mbryantms/folio/commit/e70b67ab6278328e67cd2c7242e9f91227bfb8f8))
* update dependency brace-expansion@&gt;=5.0.0 &lt;5.0.9 to v5.0.12 ([#810](https://github.com/mbryantms/folio/issues/810)) ([d6f118c](https://github.com/mbryantms/folio/commit/d6f118c20a8dec6024e569ef026832713b6be743))
* update dependency brace-expansion@&lt;1.1.18 to v1.1.21 ([#808](https://github.com/mbryantms/folio/issues/808)) ([1e28843](https://github.com/mbryantms/folio/commit/1e2884359e5b4e688048ad4d8356833c68725655))
* update dependency browserslist@&lt;4.28.9 to v4.29.0 ([#813](https://github.com/mbryantms/folio/issues/813)) ([120ff34](https://github.com/mbryantms/folio/commit/120ff348cad99c1ab7bf1f1836dcfd3bb69068bf))
* update dependency lucide-react to v1.46.0 ([#805](https://github.com/mbryantms/folio/issues/805)) ([e4450c6](https://github.com/mbryantms/folio/commit/e4450c640425b17fbf709ae9056d6f20242932ab))
* update dependency next-intl to v4.14.5 ([#806](https://github.com/mbryantms/folio/issues/806)) ([dbb9d0e](https://github.com/mbryantms/folio/commit/dbb9d0ed74b1a0ff47135dd75fc8c5f4f9f0ec84))
* update dependency pnpm to v12.4.2 ([#812](https://github.com/mbryantms/folio/issues/812)) ([7e344e8](https://github.com/mbryantms/folio/commit/7e344e88d55a77889a79239bbfd521af2ec0a4b0))
* update dependency tailwind-merge to v3.7.0 ([#799](https://github.com/mbryantms/folio/issues/799)) ([996de14](https://github.com/mbryantms/folio/commit/996de143711bfa22f5574b57b91aa72e081301a9))
* update dependency zod to v4.6.3 ([#801](https://github.com/mbryantms/folio/issues/801)) ([cbbbd58](https://github.com/mbryantms/folio/commit/cbbbd58b538a4105d8e81552b794029cd905a93d))
* update dependency zod to v4.6.4 ([#802](https://github.com/mbryantms/folio/issues/802)) ([4881b59](https://github.com/mbryantms/folio/commit/4881b59c6d7112a94b478c86d213422ad325a8d3))
* update dependency zod to v4.6.5 ([#803](https://github.com/mbryantms/folio/issues/803)) ([cbd731d](https://github.com/mbryantms/folio/commit/cbd731df703d5e363b86e58b72944e6bc84183ec))
* update docker/build-push-action digest to c3c9e26 ([#811](https://github.com/mbryantms/folio/issues/811)) ([dc5cb58](https://github.com/mbryantms/folio/commit/dc5cb58a870541187cc7e46862ba764d7d0755dd))
* update google/osv-scanner-action action to v2.6.0 ([#804](https://github.com/mbryantms/folio/issues/804)) ([b1d1364](https://github.com/mbryantms/folio/commit/b1d13647cd87348770e6e2297035e78835e403bb))

## [0.27.20](https://github.com/mbryantms/folio/compare/v0.27.19...v0.27.20) (2026-09-15)


### Dependencies

* update rust crate testcontainers to 0.28, drop testcontainers-modules ([#797](https://github.com/mbryantms/folio/issues/797)) ([6a668f3](https://github.com/mbryantms/folio/commit/6a668f391ce50742d48e595dc87bf22c65fa0da1))

## [0.27.19](https://github.com/mbryantms/folio/compare/v0.27.18...v0.27.19) (2026-09-15)


### Dependencies

* lock file maintenance ([#436](https://github.com/mbryantms/folio/issues/436)) ([6a6db68](https://github.com/mbryantms/folio/commit/6a6db6849b0517b4949bc22cbfa4968ab4d16cba))
* pin docker/dockerfile docker tag to bde3983 ([#786](https://github.com/mbryantms/folio/issues/786)) ([c4467ac](https://github.com/mbryantms/folio/commit/c4467acf556620faa780375575519237306159d5))
* update dependency @ai-sdk/provider-utils@&lt;4.0.34 to v4.0.51 ([#787](https://github.com/mbryantms/folio/issues/787)) ([00ce5b2](https://github.com/mbryantms/folio/commit/00ce5b283317407a3ac71be1a0f994d492522468))
* update dependency @tanstack/react-virtual to v3.14.12 ([#788](https://github.com/mbryantms/folio/issues/788)) ([af85751](https://github.com/mbryantms/folio/commit/af857517dd28c38759c73efa0d1db43d6ed7b1e8))
* update dependency cronstrue to v3.26.0 ([#794](https://github.com/mbryantms/folio/issues/794)) ([6ccf485](https://github.com/mbryantms/folio/commit/6ccf4856f1e9121f854c06fbabce113d93724d04))
* update dependency lucide-react to v1.45.0 ([#795](https://github.com/mbryantms/folio/issues/795)) ([65c2894](https://github.com/mbryantms/folio/commit/65c289420c62e1847a6f49d6b4e515dbcb78d65d))
* update dependency nanoid@&lt;3.3.19 to v3.3.19 ([#789](https://github.com/mbryantms/folio/issues/789)) ([76e9335](https://github.com/mbryantms/folio/commit/76e93353dfacf108de230b9f1473c76de1fd0c93))
* update dependency next-intl to v4.14.4 ([#790](https://github.com/mbryantms/folio/issues/790)) ([7606a8b](https://github.com/mbryantms/folio/commit/7606a8b550cd7b553011754d1608b7034e2379f4))
* update dependency pnpm to v12.4.1 ([#791](https://github.com/mbryantms/folio/issues/791)) ([92a7f73](https://github.com/mbryantms/folio/commit/92a7f732beda4bab45ca5c6043b00a8b73907352))
* update dependency react-hook-form to v7.88.0 ([#796](https://github.com/mbryantms/folio/issues/796)) ([f69bc85](https://github.com/mbryantms/folio/commit/f69bc85daf8b5102fe6760043abf7b7be8ff013d))
* update dependency zod to v4.6.2 ([#792](https://github.com/mbryantms/folio/issues/792)) ([80a922f](https://github.com/mbryantms/folio/commit/80a922f31de72fa3ed80e9db4f5099b1e248c46b))
* update nextjs monorepo to v16.3.5 ([#793](https://github.com/mbryantms/folio/issues/793)) ([f5c96ee](https://github.com/mbryantms/folio/commit/f5c96ee25894b80be33913ffc61256f538ec4fea))


### Build & CI

* **renovate:** drop the matchConfidence hold — it aborted every self-hosted run ([#784](https://github.com/mbryantms/folio/issues/784)) ([e1acd78](https://github.com/mbryantms/folio/commit/e1acd78dc6fb5556642ed739fc387e6a47e64acf))

## [0.27.18](https://github.com/mbryantms/folio/compare/v0.27.17...v0.27.18) (2026-09-13)


### Fixed

* **pwa:** make the safe-area pin sticky — stale reader geometry was un-pinning it ([#782](https://github.com/mbryantms/folio/issues/782)) ([8bd1d04](https://github.com/mbryantms/folio/commit/8bd1d04906422174afa6918e62393ff5ac451fad))

## [0.27.17](https://github.com/mbryantms/folio/compare/v0.27.16...v0.27.17) (2026-09-13)


### Fixed

* **pwa:** keep the reader's theme-color identical to the app's on dark/system themes ([#779](https://github.com/mbryantms/folio/issues/779)) ([5c71117](https://github.com/mbryantms/folio/commit/5c71117974ffe166685d8c37cfa5ebb3e1833a04))


### Build & CI

* **release:** retry the SBOM step once so a flaky syft download can't strand a release ([#780](https://github.com/mbryantms/folio/issues/780)) ([5ccf7f3](https://github.com/mbryantms/folio/commit/5ccf7f3b552af51cc43697b5c7fee4a525ee441b))

## [0.27.16](https://github.com/mbryantms/folio/compare/v0.27.15...v0.27.16) (2026-09-13)


### Fixed

* **pwa:** collapse the top safe-area pad when the OS already reserves the status bar (iPadOS 26.1+) ([#777](https://github.com/mbryantms/folio/issues/777)) ([c1ec9e1](https://github.com/mbryantms/folio/commit/c1ec9e10e7834081ab685a71d259bfe65d3cdc97))

## [0.27.15](https://github.com/mbryantms/folio/compare/v0.27.14...v0.27.15) (2026-09-13)


### Fixed

* **archive:** bound the CBR open-time sniff to small entries ([#754](https://github.com/mbryantms/folio/issues/754)) ([ea9882b](https://github.com/mbryantms/folio/commit/ea9882b14e99eec7432676d35cfcf2e752496ebb))


### Dependencies

* update dependency @types/node to v24.13.4 ([#764](https://github.com/mbryantms/folio/issues/764)) ([00a6ece](https://github.com/mbryantms/folio/commit/00a6ece3f811a83df1a5eaad52d2e7bba1938804))
* update dependency cronstrue to v3.25.0 ([#759](https://github.com/mbryantms/folio/issues/759)) ([0e25e7a](https://github.com/mbryantms/folio/commit/0e25e7abb20109e34da35436e9a9ca9553ad1c2f))
* update dependency lucide-react to v1.43.0 ([#757](https://github.com/mbryantms/folio/issues/757)) ([31b3036](https://github.com/mbryantms/folio/commit/31b303610004a61817f27111f73c142157532155))
* update dependency lucide-react to v1.44.0 ([#770](https://github.com/mbryantms/folio/issues/770)) ([780ff0b](https://github.com/mbryantms/folio/commit/780ff0b71391cd0f8de1ce054415e87293146c2b))
* update dependency next-intl to v4.14.3 ([#771](https://github.com/mbryantms/folio/issues/771)) ([12a06c1](https://github.com/mbryantms/folio/commit/12a06c1a49f8526bd18a6d9db58f1b1dc76f3cf2))
* update dependency vite to v8.3.0 ([#772](https://github.com/mbryantms/folio/issues/772)) ([f0ddb31](https://github.com/mbryantms/folio/commit/f0ddb319df1fd055741ea72eed6804a31665a7b6))
* update dependency zod to v4.6.0 ([#766](https://github.com/mbryantms/folio/issues/766)) ([badb57b](https://github.com/mbryantms/folio/commit/badb57baba86e780585b25debaab9e5373a65645))
* update dependency zod to v4.6.1 ([#767](https://github.com/mbryantms/folio/issues/767)) ([22c1691](https://github.com/mbryantms/folio/commit/22c1691991dac5d9e52b29ad51f652ec02b9e291))
* update pnpm to v12.4.0 ([#761](https://github.com/mbryantms/folio/issues/761)) ([f71040b](https://github.com/mbryantms/folio/commit/f71040bd33e84c6279d774c3c93b20819ec44f7d))
* update react monorepo to v19.3.0 ([#765](https://github.com/mbryantms/folio/issues/765)) ([6b13109](https://github.com/mbryantms/folio/commit/6b131094a9ef9a71bbe876624d6a37a513de4866))
* update react to v19.3.0 ([#763](https://github.com/mbryantms/folio/issues/763)) ([59ed266](https://github.com/mbryantms/folio/commit/59ed2666adcad0c1960ff73da700f924eecd0f03))
* update rust crate serde_with to v3.23.0 ([#755](https://github.com/mbryantms/folio/issues/755)) ([b001e41](https://github.com/mbryantms/folio/commit/b001e41526029083a7f0e82f54b734da5ce7c989))
* update rust crate uuid to v1.26.1 ([#769](https://github.com/mbryantms/folio/issues/769)) ([3edf8b0](https://github.com/mbryantms/folio/commit/3edf8b016fd2ae0eec683540f4673af34bd36c83))
* update taiki-e/install-action digest to 3f74d7c ([#762](https://github.com/mbryantms/folio/issues/762)) ([3a9bc6c](https://github.com/mbryantms/folio/commit/3a9bc6c2cd285b5ce7f5e8afb9a1d7907a9264da))
* update taiki-e/install-action digest to 9534c84 ([#758](https://github.com/mbryantms/folio/issues/758)) ([c129697](https://github.com/mbryantms/folio/commit/c129697a8a8c78ca0f0b8aef1329ece9c47e47e4))


### Build & CI

* **advisories:** self-heal the security label; pin @ai-sdk/provider-utils ([#776](https://github.com/mbryantms/folio/issues/776)) ([fe20cf7](https://github.com/mbryantms/folio/commit/fe20cf77f6ab475a6e2aa3c5517bb5c2226e0a4e))
* dependency automation — observe, don't operate ([#773](https://github.com/mbryantms/folio/issues/773)) ([20104c8](https://github.com/mbryantms/folio/commit/20104c85b0527ae4362ff960e5e4aac4afa9d48b))
* stop recording the pnpm pin in pnpm-lock.yaml ([#768](https://github.com/mbryantms/folio/issues/768)) ([ea09ef6](https://github.com/mbryantms/folio/commit/ea09ef63f839a90c4a27a999e62c812a04e7993f))

## [0.27.14](https://github.com/mbryantms/folio/compare/v0.27.13...v0.27.14) (2026-09-10)


### Fixed

* **archive:** content-sniff page entries so misnamed sidecars can't become page 0 ([#753](https://github.com/mbryantms/folio/issues/753)) ([3df976f](https://github.com/mbryantms/folio/commit/3df976fb11f51bed3d6b4d7e3453f6da6515756e))


### Dependencies

* update dependency @playwright/test to v1.63.0 ([#746](https://github.com/mbryantms/folio/issues/746)) ([eea87e7](https://github.com/mbryantms/folio/commit/eea87e77b805aec34f7cc4d08659d85b2e188620))
* update dependency @scalar/api-reference-react to v0.9.67 ([#750](https://github.com/mbryantms/folio/issues/750)) ([cabd838](https://github.com/mbryantms/folio/commit/cabd8385a2d871306a4ab8ad49539280aca1df10))
* update dependency @tanstack/react-virtual to v3.14.11 ([#751](https://github.com/mbryantms/folio/issues/751)) ([466996e](https://github.com/mbryantms/folio/commit/466996e6b6d71596ef9e729fa702ae78cd8c9e93))
* update dependency browserslist@&lt;4.28.9 to v4.28.9 ([#742](https://github.com/mbryantms/folio/issues/742)) ([f794800](https://github.com/mbryantms/folio/commit/f794800e99859d087c77dfa7546692f8011966ef))
* update dependency lucide-react to v1.42.0 ([#749](https://github.com/mbryantms/folio/issues/749)) ([73f0322](https://github.com/mbryantms/folio/commit/73f032228752da3a4f23ddeecd1458535cf9d690))
* update rust crate ipnet to v2.12.2 ([#747](https://github.com/mbryantms/folio/issues/747)) ([77988c4](https://github.com/mbryantms/folio/commit/77988c4b64924f44d69420d84eb43897c28e6956))
* update rust crate syn to v3.0.5 ([#743](https://github.com/mbryantms/folio/issues/743)) ([5a0f851](https://github.com/mbryantms/folio/commit/5a0f851eb146bd25be32f7457106a0ab02645a08))
* update taiki-e/install-action digest to c3ec0de ([#748](https://github.com/mbryantms/folio/issues/748)) ([13e1ace](https://github.com/mbryantms/folio/commit/13e1ace4fe07163402e5a87949d4bdb3eeac8d1d))
* update taiki-e/install-action digest to d438492 ([#744](https://github.com/mbryantms/folio/issues/744)) ([19cdab4](https://github.com/mbryantms/folio/commit/19cdab46fd045bbdb136cf72eb4c4f75402a2d89))
* update taiki-e/install-action digest to fa23953 ([#752](https://github.com/mbryantms/folio/issues/752)) ([f9f8391](https://github.com/mbryantms/folio/commit/f9f8391f491a2c8dd1dc82b8efc5118726fcfcd3))

## [0.27.13](https://github.com/mbryantms/folio/compare/v0.27.12...v0.27.13) (2026-09-07)


### Fixed

* **deps:** pin browserslist off the GHSA-73wf/GHSA-c83g lines (audit gate) ([#717](https://github.com/mbryantms/folio/issues/717)) ([e309023](https://github.com/mbryantms/folio/commit/e30902375c8ac5000f6df6ac9508c0a0fb5980bd))


### Dependencies

* update dependency @types/react-dom to v19.2.6 ([#734](https://github.com/mbryantms/folio/issues/734)) ([f801498](https://github.com/mbryantms/folio/commit/f801498b4f1bbfcd9655fbd2f7c8369fc0f8fbf5))
* update dependency @types/react-dom to v19.2.7 ([#735](https://github.com/mbryantms/folio/issues/735)) ([c96f375](https://github.com/mbryantms/folio/commit/c96f3753b033a43b235ad76275b4d268db2abdd5))
* update dependency lucide-react to v1.38.0 ([#720](https://github.com/mbryantms/folio/issues/720)) ([d62d507](https://github.com/mbryantms/folio/commit/d62d507bac7a8404920db493d5bca7817112e38e))
* update dependency lucide-react to v1.39.0 ([#724](https://github.com/mbryantms/folio/issues/724)) ([326bd91](https://github.com/mbryantms/folio/commit/326bd910bb5fcfc1191f5ec883c966d51e60f7c6))
* update dependency lucide-react to v1.40.0 ([#733](https://github.com/mbryantms/folio/issues/733)) ([6a35003](https://github.com/mbryantms/folio/commit/6a350031cce374db806fa2f3284fe4abef3bc34e))
* update dependency lucide-react to v1.41.0 ([#741](https://github.com/mbryantms/folio/issues/741)) ([9d54eb1](https://github.com/mbryantms/folio/commit/9d54eb1437035db29cf2817e6032442e926d475d))
* update dependency next-intl to v4.14.2 ([#723](https://github.com/mbryantms/folio/issues/723)) ([9a88d01](https://github.com/mbryantms/folio/commit/9a88d01cda1c4e3d83064c4569cbf9bc19f9e65a))
* update dependency postcss to v8.5.27 ([#731](https://github.com/mbryantms/folio/issues/731)) ([20596ed](https://github.com/mbryantms/folio/commit/20596ed0d1634ce608d77215292755ed945956fe))
* update dependency postcss to v8.5.28 ([#737](https://github.com/mbryantms/folio/issues/737)) ([ed060d8](https://github.com/mbryantms/folio/commit/ed060d805313e17b451364767a0119f23413cb8f))
* update dependency postcss@&lt;8.5.10 to v8.5.27 ([#732](https://github.com/mbryantms/folio/issues/732)) ([6c49caa](https://github.com/mbryantms/folio/commit/6c49caa8ed1e6a2f0b82e0372b53911d98f8d17e))
* update dependency postcss@&lt;8.5.10 to v8.5.28 ([#738](https://github.com/mbryantms/folio/issues/738)) ([678cd00](https://github.com/mbryantms/folio/commit/678cd007cab80fdfb789a5e87486316d885b9470))
* update dependency react-hook-form to v7.87.0 ([#718](https://github.com/mbryantms/folio/issues/718)) ([8eb8a01](https://github.com/mbryantms/folio/commit/8eb8a01a0d42383ce8700032585e40c5c5181247))
* update dependency vitest to v5 ([#736](https://github.com/mbryantms/folio/issues/736)) ([fe6fd7c](https://github.com/mbryantms/folio/commit/fe6fd7cc60f4e68d2a5715985a8c9b7e767ade0d))
* update dependency zod to v4.5.4 ([#715](https://github.com/mbryantms/folio/issues/715)) ([9a7de89](https://github.com/mbryantms/folio/commit/9a7de894cb1491fc8d95a7e2eab6feec1133a1ae))
* update docker/dockerfile docker tag to v1.27 ([#727](https://github.com/mbryantms/folio/issues/727)) ([ec5c6aa](https://github.com/mbryantms/folio/commit/ec5c6aa3cda89124ceeab40c86720a5ead890a08))
* update nextjs monorepo to v16.3.4 ([#722](https://github.com/mbryantms/folio/issues/722)) ([2fd1157](https://github.com/mbryantms/folio/commit/2fd1157a3425ef25a902d2d22e0fee9bb95f2e8c))
* update pnpm to v11.25.0 ([#713](https://github.com/mbryantms/folio/issues/713)) ([954c8d9](https://github.com/mbryantms/folio/commit/954c8d997d02aaf7b193436883ec1f1733bb874b))
* update pnpm to v12.3.4 ([#740](https://github.com/mbryantms/folio/issues/740)) ([ec1c1d9](https://github.com/mbryantms/folio/commit/ec1c1d9478d7ab62cb7e1d2faa48e32ba2fedb87))
* update rust crate constant_time_eq to 0.6 ([#719](https://github.com/mbryantms/folio/issues/719)) ([5ee2c8b](https://github.com/mbryantms/folio/commit/5ee2c8bcfb9836634e57fb320873e7624be59934))
* update rust crate lru to v0.18.4 ([#730](https://github.com/mbryantms/folio/issues/730)) ([b3f17a1](https://github.com/mbryantms/folio/commit/b3f17a193c24f789c746f1ec85d5f037dca9179b))
* update rust crate tower-http to v0.7.1 ([#721](https://github.com/mbryantms/folio/issues/721)) ([6cf570d](https://github.com/mbryantms/folio/commit/6cf570dba858d633b9b34c95b798af9b8bb9ceb0))
* update rust to v1.98.1 ([#729](https://github.com/mbryantms/folio/issues/729)) ([620bb9b](https://github.com/mbryantms/folio/commit/620bb9b5c95d032646f5e7fc217173d1143bbf79))
* update taiki-e/install-action digest to 0758d23 ([#716](https://github.com/mbryantms/folio/issues/716)) ([644c8d0](https://github.com/mbryantms/folio/commit/644c8d0f31b33209f5c2fc08ba2731f1ab793981))
* update taiki-e/install-action digest to 5bf6ce0 ([#725](https://github.com/mbryantms/folio/issues/725)) ([ed46dbb](https://github.com/mbryantms/folio/commit/ed46dbbb6b605060f71a99bb545b8b9eac1e630b))
* update taiki-e/install-action digest to 7b8d471 ([#726](https://github.com/mbryantms/folio/issues/726)) ([7ff472b](https://github.com/mbryantms/folio/commit/7ff472bfb72d244bd03fb5e1ba5338d618e3437e))
* update taiki-e/install-action digest to 84f5ac3 ([#739](https://github.com/mbryantms/folio/issues/739)) ([dfe7308](https://github.com/mbryantms/folio/commit/dfe7308efe06e4c95a06ce34a8cc4f05eba5d9a1))

## [0.27.12](https://github.com/mbryantms/folio/compare/v0.27.11...v0.27.12) (2026-09-01)


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.66 ([#707](https://github.com/mbryantms/folio/issues/707)) ([9b752a4](https://github.com/mbryantms/folio/commit/9b752a4884a4e65779910ed258af7e075a52fb26))
* update dependency @tanstack/react-table to v9.2.4 ([#709](https://github.com/mbryantms/folio/issues/709)) ([28a9658](https://github.com/mbryantms/folio/commit/28a9658dccfc15797e78660e1e714cff84837743))
* update dependency @vitejs/plugin-react to v6.1.1 ([#703](https://github.com/mbryantms/folio/issues/703)) ([fdabe4d](https://github.com/mbryantms/folio/commit/fdabe4d9127133323fb3365faf30ad5791caedcc))
* update dependency lucide-react to v1.35.0 ([#705](https://github.com/mbryantms/folio/issues/705)) ([baebeb9](https://github.com/mbryantms/folio/commit/baebeb9ed83277bb042ea9443cb861f1c31f7224))
* update dependency lucide-react to v1.37.0 ([#712](https://github.com/mbryantms/folio/issues/712)) ([40cd3dd](https://github.com/mbryantms/folio/commit/40cd3dd7ace12bbcc861a5c2a1725d351ad318cc))
* update dependency next-intl to v4.14.1 ([#706](https://github.com/mbryantms/folio/issues/706)) ([1964b20](https://github.com/mbryantms/folio/commit/1964b2004395e6472281ed7882df3e8cff0316d2))
* update dependency zod to v4.5.1 ([#710](https://github.com/mbryantms/folio/issues/710)) ([d331b22](https://github.com/mbryantms/folio/commit/d331b22dda0218a0fd63aa3ec7e570107c3bfc7e))
* update dependency zod to v4.5.2 ([#711](https://github.com/mbryantms/folio/issues/711)) ([592521b](https://github.com/mbryantms/folio/commit/592521b3d5a911fec5b83199332f9c5cbda5d2c8))
* update rust crate hyper to v1.11.1 ([#708](https://github.com/mbryantms/folio/issues/708)) ([fa1d495](https://github.com/mbryantms/folio/commit/fa1d495bb858dbd9ba674468665e56c9247491b9))
* update rust crate lru to v0.18.3 ([#702](https://github.com/mbryantms/folio/issues/702)) ([ff2f302](https://github.com/mbryantms/folio/commit/ff2f30204b3672af2ed1b31858b0aadeb1b721fc))

## [0.27.11](https://github.com/mbryantms/folio/compare/v0.27.10...v0.27.11) (2026-08-30)


### Fixed

* **reader:** survive the standalone-PWA resume wedge that kills swipe ([#701](https://github.com/mbryantms/folio/issues/701)) ([1ee493a](https://github.com/mbryantms/folio/commit/1ee493aa2404bc962cb5465f853d538b7ae4cbed))


### Dependencies

* update dependency @tanstack/react-query to v5.102.8 ([#698](https://github.com/mbryantms/folio/issues/698)) ([5fafff0](https://github.com/mbryantms/folio/commit/5fafff0070143ffe971db69fe93d2136d510e3a8))
* update dependency @testing-library/react to v16.3.3 ([#700](https://github.com/mbryantms/folio/issues/700)) ([dd0a00b](https://github.com/mbryantms/folio/commit/dd0a00bc205fcc72e1a68bfd6bb2fb701fc8166d))
* update rust crate argon2 to 0.6 ([#699](https://github.com/mbryantms/folio/issues/699)) ([96c7763](https://github.com/mbryantms/folio/commit/96c77630b28461e36625105f50f7af54bae7a921))
* update taiki-e/install-action digest to 1ed6d7b ([#696](https://github.com/mbryantms/folio/issues/696)) ([47c8911](https://github.com/mbryantms/folio/commit/47c89112ab6fc158af2c956ff92e8e002bc269b8))

## [0.27.10](https://github.com/mbryantms/folio/compare/v0.27.9...v0.27.10) (2026-08-30)


### Fixed

* **reader:** exempt the page strip from the page-turn drag ([#695](https://github.com/mbryantms/folio/issues/695)) ([cb99b48](https://github.com/mbryantms/folio/commit/cb99b48b070d1c53ebbc7ac6a9c09f52e8190949))


### Dependencies

* update dependency @tanstack/react-query to v5.102.5 ([#687](https://github.com/mbryantms/folio/issues/687)) ([f6d4621](https://github.com/mbryantms/folio/commit/f6d4621d7217b6b7e03f7c057d2477a57a7636fe))
* update dependency js-yaml@&gt;=4.0.0 &lt;4.3.1 to v4.3.2 ([#691](https://github.com/mbryantms/folio/issues/691)) ([9442f17](https://github.com/mbryantms/folio/commit/9442f1708d0dad0c8fd64243795f08838ca538d8))
* update dependency next to v16.3.3 ([#686](https://github.com/mbryantms/folio/issues/686)) ([ab8b1bf](https://github.com/mbryantms/folio/commit/ab8b1bfb9b9643a7a04dd6451b8e72f5740649be))
* update dependency next-intl to v4.14.0 ([#694](https://github.com/mbryantms/folio/issues/694)) ([8c2895f](https://github.com/mbryantms/folio/commit/8c2895f0a1ac13d92f39c476dab7d68e2f6c132f))
* update dependency sharp@&lt;0.35.0 to v0.35.4 ([#688](https://github.com/mbryantms/folio/issues/688)) ([a25c1d5](https://github.com/mbryantms/folio/commit/a25c1d5bb4ec311260c95e57c7dd3cfac8ec55b6))
* update nextjs monorepo to v16.3.3 ([#684](https://github.com/mbryantms/folio/issues/684)) ([7a4b3ab](https://github.com/mbryantms/folio/commit/7a4b3abdc92918c20701f90748674781392dc776))
* update rust crate uuid to v1.26.0 ([#692](https://github.com/mbryantms/folio/issues/692)) ([a577734](https://github.com/mbryantms/folio/commit/a577734eaaad75e2278f352ba4f8efd9fd8b2302))
* update softprops/action-gh-release digest to efb3536 ([#693](https://github.com/mbryantms/folio/issues/693)) ([1714cd7](https://github.com/mbryantms/folio/commit/1714cd72df80b92f8c087c3e87b8c7cbb5adc55f))
* update taiki-e/install-action digest to 742a331 ([#689](https://github.com/mbryantms/folio/issues/689)) ([6505b34](https://github.com/mbryantms/folio/commit/6505b34182b11a3762397aab3cbb5cc30d5b33fc))
* update tanstack ([#690](https://github.com/mbryantms/folio/issues/690)) ([953246f](https://github.com/mbryantms/folio/commit/953246f4f7cb62e092f42ca5ab0229d5b571934a))

## [0.27.9](https://github.com/mbryantms/folio/compare/v0.27.8...v0.27.9) (2026-08-28)


### Fixed

* **ci:** repair the weekly Security job — event-listener bump, osv action path, OSV ignore list ([#670](https://github.com/mbryantms/folio/issues/670)) ([42aac98](https://github.com/mbryantms/folio/commit/42aac9870def6e40a582059029d337455ac5735f))


### Dependencies

* update dependency @tanstack/react-query to v5.102.1 ([#672](https://github.com/mbryantms/folio/issues/672)) ([d4cece0](https://github.com/mbryantms/folio/commit/d4cece008eeac432fffbe09ce621977b626aa6b9))
* update dependency @tanstack/react-query to v5.102.2 ([#677](https://github.com/mbryantms/folio/issues/677)) ([d44a6ff](https://github.com/mbryantms/folio/commit/d44a6ffc5625315109f33686e8c2b0f165c3f9b3))
* update dependency @tanstack/react-query to v5.102.3 ([#683](https://github.com/mbryantms/folio/issues/683)) ([4a3cbeb](https://github.com/mbryantms/folio/commit/4a3cbeb1117e0150f67aa93d564953f3c17e7fb7))
* update dependency @types/react-dom to v19.2.5 ([#678](https://github.com/mbryantms/folio/issues/678)) ([84a4c5c](https://github.com/mbryantms/folio/commit/84a4c5ce7297927166fa7d27d25a367e64a41093))
* update dependency lucide-react to v1.34.0 ([#680](https://github.com/mbryantms/folio/issues/680)) ([f93671d](https://github.com/mbryantms/folio/commit/f93671dccc0a7b277e5e29db0ab29f891b5f7f88))
* update pnpm to v11.23.0 ([#676](https://github.com/mbryantms/folio/issues/676)) ([e27ceed](https://github.com/mbryantms/folio/commit/e27ceedbb88d3caa76f67e47df174b09aa16856c))
* update pnpm to v11.24.0 ([#681](https://github.com/mbryantms/folio/issues/681)) ([db5313a](https://github.com/mbryantms/folio/commit/db5313a1e6564bcac7cd12cb6588c7f54ddb2658))
* update rust crate quick-xml to 0.42 ([#673](https://github.com/mbryantms/folio/issues/673)) ([9a470db](https://github.com/mbryantms/folio/commit/9a470dba144bd5e909550b7e6e1045d1df27a472))
* update rust crate syn to v3.0.4 ([#679](https://github.com/mbryantms/folio/issues/679)) ([600df26](https://github.com/mbryantms/folio/commit/600df264aa2ffdf92b00eed898a1d4a579431779))
* update taiki-e/install-action digest to 37f7c57 ([#682](https://github.com/mbryantms/folio/issues/682)) ([471e7e8](https://github.com/mbryantms/folio/commit/471e7e830750dd57d2c31bb290f9d40f50698e8b))
* update taiki-e/install-action digest to fcf5432 ([#675](https://github.com/mbryantms/folio/issues/675)) ([736fb5f](https://github.com/mbryantms/folio/commit/736fb5f61a7d756c60d240658392d7895fe7c5df))

## [0.27.8](https://github.com/mbryantms/folio/compare/v0.27.7...v0.27.8) (2026-08-25)


### Fixed

* **reader:** bind swipe drag via touch events on coarse-pointer devices ([#667](https://github.com/mbryantms/folio/issues/667)) ([22916c1](https://github.com/mbryantms/folio/commit/22916c197ac5706897eb4a3c6caf22c95f026c78))


### Dependencies

* update dependency react-hook-form to v7.86.0 ([#666](https://github.com/mbryantms/folio/issues/666)) ([4c1e053](https://github.com/mbryantms/folio/commit/4c1e053d5b71f188a7f32735f3ba70d39907659e))
* update rust crate log to v0.4.34 ([#669](https://github.com/mbryantms/folio/issues/669)) ([24d599d](https://github.com/mbryantms/folio/commit/24d599d2e3e6799cdf94e7e1b351015ea148a5b8))
* update rust crate uuid to v1.25.0 ([#668](https://github.com/mbryantms/folio/issues/668)) ([826d974](https://github.com/mbryantms/folio/commit/826d974ef0b384017221d4abf2fb81c5642f9962))
* update taiki-e/install-action digest to b6ff580 ([#664](https://github.com/mbryantms/folio/issues/664)) ([7aa883b](https://github.com/mbryantms/folio/commit/7aa883baf3599ad06f09b3d0cbf4d7845f2e42d9))

## [0.27.7](https://github.com/mbryantms/folio/compare/v0.27.6...v0.27.7) (2026-08-24)


### Fixed

* clear clippy 1.98 lints blocking the rust toolchain bump ([#661](https://github.com/mbryantms/folio/issues/661)) ([d059ec7](https://github.com/mbryantms/folio/commit/d059ec74fe084ea3a217d1b25c72147bc002ca3a))


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.65 ([#662](https://github.com/mbryantms/folio/issues/662)) ([e76813c](https://github.com/mbryantms/folio/commit/e76813c72b34346927fd6819912f7174661c71f8))
* update dependency @vitejs/plugin-react to v6.1.0 ([#657](https://github.com/mbryantms/folio/issues/657)) ([b8b019a](https://github.com/mbryantms/folio/commit/b8b019af5469f2a65eba345cfa742a86087155db))
* update dependency vite to v8.2.2 ([#659](https://github.com/mbryantms/folio/issues/659)) ([cd61f20](https://github.com/mbryantms/folio/commit/cd61f209b9e5f653ab73462821673972bcabe357))
* update nextjs monorepo to v16.3.2 ([#663](https://github.com/mbryantms/folio/issues/663)) ([0aab290](https://github.com/mbryantms/folio/commit/0aab29004c83de482e899f449fecee8b9e35a3d2))
* update rust crate blake3 to v1.8.7 ([#660](https://github.com/mbryantms/folio/issues/660)) ([d33c648](https://github.com/mbryantms/folio/commit/d33c648365b7265aa806297a12553e04945b8825))
* update rust-toolchain ([#655](https://github.com/mbryantms/folio/issues/655)) ([6e2fc95](https://github.com/mbryantms/folio/commit/6e2fc950d3343ebfea140ea5fce897e1a785f62d))
* update taiki-e/install-action digest to 6cd1350 ([#656](https://github.com/mbryantms/folio/issues/656)) ([816ea6c](https://github.com/mbryantms/folio/commit/816ea6c5ce375cc6741da90530e70a6a7be5dc43))

## [0.27.6](https://github.com/mbryantms/folio/compare/v0.27.5...v0.27.6) (2026-08-22)


### Fixed

* **web:** force @swc/helpers into the standalone bundle; smoke-test images in CI ([#652](https://github.com/mbryantms/folio/issues/652)) ([2e09714](https://github.com/mbryantms/folio/commit/2e0971491867c48d991d9eb749bc645ae7aaafa4))

## [0.27.5](https://github.com/mbryantms/folio/compare/v0.27.4...v0.27.5) (2026-08-22)


### Fixed

* **deps:** repair nanoid override selector and bump h2 for RUSTSEC-2026-0258 ([#646](https://github.com/mbryantms/folio/issues/646)) ([0b90a6a](https://github.com/mbryantms/folio/commit/0b90a6a17f90b77028e4ede7221d71399728e502))


### Dependencies

* update dependency @axe-core/playwright to v4.13.0 ([#635](https://github.com/mbryantms/folio/issues/635)) ([f50221e](https://github.com/mbryantms/folio/commit/f50221e66274f2d5dcb27a6e03b5e2161d9431af))
* update dependency @hookform/resolvers to v5.9.1 ([#642](https://github.com/mbryantms/folio/issues/642)) ([df56659](https://github.com/mbryantms/folio/commit/df56659d01c01b6c0deee6dcca55b6337fd8f0e5))
* update dependency @scalar/api-reference-react to v0.9.63 ([#639](https://github.com/mbryantms/folio/issues/639)) ([7de4ad6](https://github.com/mbryantms/folio/commit/7de4ad6817aa9045597fcffc5295e0baa3e2802f))
* update dependency @tanstack/react-virtual to v3.14.10 ([#647](https://github.com/mbryantms/folio/issues/647)) ([2e3be8e](https://github.com/mbryantms/folio/commit/2e3be8e78f384872686b6eae7aa2cc5795012e02))
* update dependency cron-parser to v5.9.0 ([#640](https://github.com/mbryantms/folio/issues/640)) ([a62b7d7](https://github.com/mbryantms/folio/commit/a62b7d79c8fff12ecf967718f984685e2bc139ee))
* update dependency lucide-react to v1.33.0 ([#651](https://github.com/mbryantms/folio/issues/651)) ([9a3ef32](https://github.com/mbryantms/folio/commit/9a3ef3222d05aacb3839b2fb0770e958310a0e6b))
* update dependency next-intl to v4.13.7 ([#648](https://github.com/mbryantms/folio/issues/648)) ([b10d5d5](https://github.com/mbryantms/folio/commit/b10d5d5ecff2a392efc91fe2fc2f0bbedf875be1))
* update dependency vitest to v4.1.11 ([#649](https://github.com/mbryantms/folio/issues/649)) ([86e2219](https://github.com/mbryantms/folio/commit/86e2219c338dfc110904fa7d6d0e1e115aa34213))
* update dependency zustand to v5.0.15 ([#638](https://github.com/mbryantms/folio/issues/638)) ([c4235e0](https://github.com/mbryantms/folio/commit/c4235e0fda1070564f112dd43d036e9cddadbdde))
* update docker/setup-buildx-action digest to 37fe631 ([#645](https://github.com/mbryantms/folio/issues/645)) ([3fd50c6](https://github.com/mbryantms/folio/commit/3fd50c684276ec9b94892950186233bce854a6d0))
* update google/osv-scanner-action action to v2.5.1 ([#650](https://github.com/mbryantms/folio/issues/650)) ([759645f](https://github.com/mbryantms/folio/commit/759645ffe1e7ff2b09a2d088f18dc960aecf5c83))
* update nextjs monorepo to v16.3.1 ([#641](https://github.com/mbryantms/folio/issues/641)) ([c50f100](https://github.com/mbryantms/folio/commit/c50f10030b85e2e83f7384a216d34a022ec82830))
* update pnpm to v11.22.0 ([#644](https://github.com/mbryantms/folio/issues/644)) ([546d5c9](https://github.com/mbryantms/folio/commit/546d5c91fc33b743292fa2ffef8642551d7760ae))
* update rust crate futures to v0.3.34 ([#634](https://github.com/mbryantms/folio/issues/634)) ([ae65f84](https://github.com/mbryantms/folio/commit/ae65f84251fc5bed70fba6f32c58f9940787eb04))
* update rust crate uuid to v1.24.1 ([#643](https://github.com/mbryantms/folio/issues/643)) ([96a4186](https://github.com/mbryantms/folio/commit/96a418670ee7b7e0d88f3f9d328ac544f2d692de))
* update sea-orm + sqlx to v2.0.2 ([#637](https://github.com/mbryantms/folio/issues/637)) ([d7629ae](https://github.com/mbryantms/folio/commit/d7629aebdae4d10547e0210291180b919ea8fe11))
* update taiki-e/install-action digest to 82cd3e7 ([#633](https://github.com/mbryantms/folio/issues/633)) ([322800a](https://github.com/mbryantms/folio/commit/322800a86c02fa8f7f0113836a113984412169e0))

## [0.27.4](https://github.com/mbryantms/folio/compare/v0.27.3...v0.27.4) (2026-08-13)


### Fixed

* **deps:** pin nanoid off the GHSA-2v37-7h3g-55p8 line ([#612](https://github.com/mbryantms/folio/issues/612)) ([385a00d](https://github.com/mbryantms/folio/commit/385a00d3d4973fce5eed9ef8d647767f03611538))


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.61 ([#617](https://github.com/mbryantms/folio/issues/617)) ([a23e960](https://github.com/mbryantms/folio/commit/a23e960afcdbb0557ed6d1e2e52ab85c7f0d86ed))
* update dependency @tanstack/react-table to v9 ([#603](https://github.com/mbryantms/folio/issues/603)) ([c9f4eb0](https://github.com/mbryantms/folio/commit/c9f4eb0227e5e522c9a05bdae7799f1ea66c04ca))
* update dependency cron-parser to v5.8.0 ([#630](https://github.com/mbryantms/folio/issues/630)) ([00762b1](https://github.com/mbryantms/folio/commit/00762b1505e00fc1cc87d4d70f8062c1953e0f64))
* update dependency cron-parser to v5.8.1 ([#631](https://github.com/mbryantms/folio/issues/631)) ([1cceaa5](https://github.com/mbryantms/folio/commit/1cceaa573f336e2b2bb08f9d2384902c266915b5))
* update dependency esbuild to v0.28.2 ([#622](https://github.com/mbryantms/folio/issues/622)) ([4bcd403](https://github.com/mbryantms/folio/commit/4bcd403eb2a4d29e6f8a7639673e2c321c939a1c))
* update dependency esbuild@&lt;0.28.1 to v0.28.2 ([#623](https://github.com/mbryantms/folio/issues/623)) ([5645b21](https://github.com/mbryantms/folio/commit/5645b21566b9e8cb794e83af2b29aab1817b6785))
* update dependency lucide-react to v1.29.0 ([#610](https://github.com/mbryantms/folio/issues/610)) ([b1d798d](https://github.com/mbryantms/folio/commit/b1d798d38ebe20f928b176898443efe97ab75e5b))
* update dependency lucide-react to v1.30.0 ([#616](https://github.com/mbryantms/folio/issues/616)) ([f6410c0](https://github.com/mbryantms/folio/commit/f6410c06ac3312b345b5f5bf20388f2284ae7065))
* update dependency lucide-react to v1.31.0 ([#626](https://github.com/mbryantms/folio/issues/626)) ([ea0ba2f](https://github.com/mbryantms/folio/commit/ea0ba2fcc6fb870de7c518b8feef296d1d875487))
* update dependency nanoid@&lt;3.3.17 to v3.3.18 ([#618](https://github.com/mbryantms/folio/issues/618)) ([0a11c98](https://github.com/mbryantms/folio/commit/0a11c98ee98afdf2ab2fa6a8852cc6930839617e))
* update dependency next-intl to v4.13.6 ([#632](https://github.com/mbryantms/folio/issues/632)) ([f80342e](https://github.com/mbryantms/folio/commit/f80342e169f30b8091c0a14d8dd3233d49fb3f4c))
* update dependency postcss to v8.5.26 ([#608](https://github.com/mbryantms/folio/issues/608)) ([19248d1](https://github.com/mbryantms/folio/commit/19248d17858d8e0d6ffe86a3626ff5f69640e33a))
* update dependency postcss@&lt;8.5.10 to v8.5.26 ([#609](https://github.com/mbryantms/folio/issues/609)) ([8fd3b52](https://github.com/mbryantms/folio/commit/8fd3b52e58a2c56b3fdaf29516c6143043fe56a7))
* update dependency react-hook-form to v7.85.0 ([#619](https://github.com/mbryantms/folio/issues/619)) ([f7e824b](https://github.com/mbryantms/folio/commit/f7e824be26454ed1a123e8207a3bd39fbe236d39))
* update dependency sonner to v2.0.8 ([#624](https://github.com/mbryantms/folio/issues/624)) ([3f873ac](https://github.com/mbryantms/folio/commit/3f873acd214a88ba2f83cf6c5ec7ba1f1bf6ac91))
* update dependency vite to v8.2.1 ([#611](https://github.com/mbryantms/folio/issues/611)) ([03c19a7](https://github.com/mbryantms/folio/commit/03c19a762076ca42d5cd41e6ae49aec3939e63c8))
* update google/osv-scanner-action action to v2.5.0 ([#615](https://github.com/mbryantms/folio/issues/615)) ([6a70470](https://github.com/mbryantms/folio/commit/6a704704ebc4c0cffbd30f109daeb66dc775021b))
* update pnpm to v11.21.0 ([#627](https://github.com/mbryantms/folio/issues/627)) ([d3566a3](https://github.com/mbryantms/folio/commit/d3566a3014123b55579fbc2fbf36d0086ef42cf7))
* update rust crate async-trait to v0.1.92 ([#621](https://github.com/mbryantms/folio/issues/621)) ([07a0c44](https://github.com/mbryantms/folio/commit/07a0c44c4f596702c85c8c82bb0f3206ad76850b))
* update rust crate blake3 to v1.8.6 ([#604](https://github.com/mbryantms/folio/issues/604)) ([aae270d](https://github.com/mbryantms/folio/commit/aae270ddca5cfbb123d15e012b52840827174c8c))
* update rust crate serde_with to v3.22.0 ([#625](https://github.com/mbryantms/folio/issues/625)) ([209ec67](https://github.com/mbryantms/folio/commit/209ec673c77267afb0fe9e5158959910ba50957b))
* update rust crate thiserror to v2.0.20 ([#620](https://github.com/mbryantms/folio/issues/620)) ([9f09987](https://github.com/mbryantms/folio/commit/9f09987a10858667e2c533084b18a58f8b82c990))
* update taiki-e/install-action digest to 7f4eb89 ([#607](https://github.com/mbryantms/folio/issues/607)) ([480a4eb](https://github.com/mbryantms/folio/commit/480a4ebcdba83b473567932fb59a6d73071039e6))
* update taiki-e/install-action digest to b20dedc ([#629](https://github.com/mbryantms/folio/issues/629)) ([9683961](https://github.com/mbryantms/folio/commit/96839614bc2c6ea445ff52e78e5db1e82e007761))

## [0.27.3](https://github.com/mbryantms/folio/compare/v0.27.2...v0.27.3) (2026-08-07)


### Fixed

* **deps:** close the npm + cargo advisory gates blocking every dep PR ([#585](https://github.com/mbryantms/folio/issues/585)) ([f4bbef0](https://github.com/mbryantms/folio/commit/f4bbef06f189e21244102346dc07bf77d137d802))


### Dependencies

* update dependency @hookform/resolvers to v5.7.1 ([#595](https://github.com/mbryantms/folio/issues/595)) ([1accfc2](https://github.com/mbryantms/folio/commit/1accfc2eecb138d86d1f41c33b462ce802efcb39))
* update dependency @playwright/test to v1.62.1 ([#574](https://github.com/mbryantms/folio/issues/574)) ([a59ef67](https://github.com/mbryantms/folio/commit/a59ef67aa680400b9b92b3c402e28a3af37513f6))
* update dependency @scalar/api-reference-react to v0.9.60 ([#575](https://github.com/mbryantms/folio/issues/575)) ([335bec2](https://github.com/mbryantms/folio/commit/335bec29aa81e9438932a252ae9860ff309410d0))
* update dependency @tanstack/react-virtual to v3.14.9 ([#576](https://github.com/mbryantms/folio/issues/576)) ([233220c](https://github.com/mbryantms/folio/commit/233220c28d202a5abdb359d63fdddff971f32e87))
* update dependency @vitejs/plugin-react to v6.0.5 ([#577](https://github.com/mbryantms/folio/issues/577)) ([7cf0809](https://github.com/mbryantms/folio/commit/7cf0809e0dc057138c422237eade60d596e76e86))
* update dependency cron-parser to v5.7.0 ([#596](https://github.com/mbryantms/folio/issues/596)) ([bdce392](https://github.com/mbryantms/folio/commit/bdce39249110aecbc6e40b3a8da416dab5c93e90))
* update dependency lucide-react to v1.28.0 ([#597](https://github.com/mbryantms/folio/issues/597)) ([68f6a1d](https://github.com/mbryantms/folio/commit/68f6a1ddb5a2ef0f296d65fe683842b5f2f1b33d))
* update dependency next-intl to v4.13.5 ([#580](https://github.com/mbryantms/folio/issues/580)) ([0c3a75b](https://github.com/mbryantms/folio/commit/0c3a75b751ee8fcd2958deb0905c14b12fc328ee))
* update dependency postcss to v8.5.25 ([#581](https://github.com/mbryantms/folio/issues/581)) ([aa40043](https://github.com/mbryantms/folio/commit/aa40043591d3b6372a828e9d5ccbbc6a5ae511bf))
* update dependency postcss@&lt;8.5.10 to v8.5.25 ([#582](https://github.com/mbryantms/folio/issues/582)) ([ba5c91d](https://github.com/mbryantms/folio/commit/ba5c91dd41cda37a00ddb32a20dc8343dbd37016))
* update dependency react-hook-form to v7.84.0 ([#598](https://github.com/mbryantms/folio/issues/598)) ([33cb010](https://github.com/mbryantms/folio/commit/33cb0107176a07f923df24b9865d1a0edb7d13eb))
* update dependency vite to v8.2.0 ([#599](https://github.com/mbryantms/folio/issues/599)) ([e371ca5](https://github.com/mbryantms/folio/commit/e371ca5a62c7a9b3dfc8c013b26c030c94539fda))
* update docker/dockerfile docker tag to v1.26 ([#600](https://github.com/mbryantms/folio/issues/600)) ([27e6f7d](https://github.com/mbryantms/folio/commit/27e6f7da1a1428aabd90aa6de596598b049fcf01))
* update dorny/paths-filter digest to ceb8a2b ([#570](https://github.com/mbryantms/folio/issues/570)) ([94a5424](https://github.com/mbryantms/folio/commit/94a5424bf7f018538a3463e1516693c4fcb7a42c))
* update mozilla-actions/sccache-action action to v0.0.11 ([#583](https://github.com/mbryantms/folio/issues/583)) ([f67c994](https://github.com/mbryantms/folio/commit/f67c99477399352e12c7cba529df4aaf88dc23f3))
* update nextjs monorepo to v16.3.0 ([#601](https://github.com/mbryantms/folio/issues/601)) ([ac4e305](https://github.com/mbryantms/folio/commit/ac4e30510e6cf638e20dfe98ef71709b361742f1))
* update pnpm to v11.20.0 ([#584](https://github.com/mbryantms/folio/issues/584)) ([c67d072](https://github.com/mbryantms/folio/commit/c67d072686714d4189b77ae4fdff59a71d4efabd))
* update pnpm/action-setup digest to 0977fd9 ([#571](https://github.com/mbryantms/folio/issues/571)) ([62a10a8](https://github.com/mbryantms/folio/commit/62a10a8abbfe004408fe22e105290c271e19420a))
* update react monorepo ([#586](https://github.com/mbryantms/folio/issues/586)) ([6a5f80c](https://github.com/mbryantms/folio/commit/6a5f80c8bda821eb2de84300a9aea7e205bdb93b))
* update rust crate base64 to v0.23.1 ([#587](https://github.com/mbryantms/folio/issues/587)) ([62c3c75](https://github.com/mbryantms/folio/commit/62c3c75c1e1e246cb0a7ff423e1b76e0b9c2aa18))
* update rust crate data-encoding to v2.11.1 ([#588](https://github.com/mbryantms/folio/issues/588)) ([35aec4e](https://github.com/mbryantms/folio/commit/35aec4e0f20cb400ee1cf7f0d2c4b38d6dae252a))
* update rust crate globset to v0.4.20 ([#589](https://github.com/mbryantms/folio/issues/589)) ([47c0ebe](https://github.com/mbryantms/folio/commit/47c0ebe57ef75b07e039c20d3c694bffdd13baa4))
* update rust crate ipnet to v2.12.1 ([#590](https://github.com/mbryantms/folio/issues/590)) ([6feab24](https://github.com/mbryantms/folio/commit/6feab24aee8ab61f3f36b26b24ba78b1eb96cd60))
* update rust crate lettre to v0.11.23 ([#591](https://github.com/mbryantms/folio/issues/591)) ([e618a23](https://github.com/mbryantms/folio/commit/e618a23e78915a950b8808d93efe03541010202b))
* update rust crate lru to v0.18.2 ([#592](https://github.com/mbryantms/folio/issues/592)) ([65899c0](https://github.com/mbryantms/folio/commit/65899c0c33b44a9aea996c3c2cd0bb9e4a3dee23))
* update rust crate tesseract-rs to 0.4 ([#602](https://github.com/mbryantms/folio/issues/602)) ([c447009](https://github.com/mbryantms/folio/commit/c44700954211530d64fb19d45f842537e6060281))
* update rust crate time to v0.3.55 ([#593](https://github.com/mbryantms/folio/issues/593)) ([8a7dee3](https://github.com/mbryantms/folio/commit/8a7dee3cd4b0b8673a22c72dfb17304d75127342))
* update sea-orm + sqlx to v2.0.1 ([#594](https://github.com/mbryantms/folio/issues/594)) ([0d5f88f](https://github.com/mbryantms/folio/commit/0d5f88ff3e8b4f4479f034825756688358dd7522))
* update swatinem/rust-cache digest to 6323deb ([#572](https://github.com/mbryantms/folio/issues/572)) ([6233d3a](https://github.com/mbryantms/folio/commit/6233d3aa5175afcbe1007365bb522281befb5833))
* update taiki-e/install-action digest to 065d6a0 ([#568](https://github.com/mbryantms/folio/issues/568)) ([d447b77](https://github.com/mbryantms/folio/commit/d447b7787155d79e4d6d9adb8157c3eb451018b9))
* update taiki-e/install-action digest to 91ddec7 ([#573](https://github.com/mbryantms/folio/issues/573)) ([ded4d8b](https://github.com/mbryantms/folio/commit/ded4d8b985d21820aa4bd45d73dfdfe2137614ac))

## [0.27.2](https://github.com/mbryantms/folio/compare/v0.27.1...v0.27.2) (2026-07-29)


### Fixed

* **metadata:** actually record field provenance from the scanner and sidecar applies ([#567](https://github.com/mbryantms/folio/issues/567)) ([ad7295b](https://github.com/mbryantms/folio/commit/ad7295b2ae0cda590fd9989c4005d90b73acc134))


### Dependencies

* update docker/login-action digest to dbcb813 ([#565](https://github.com/mbryantms/folio/issues/565)) ([66ead75](https://github.com/mbryantms/folio/commit/66ead75833e72477ada48da0d377c8d42696c327))

## [0.27.1](https://github.com/mbryantms/folio/compare/v0.27.0...v0.27.1) (2026-07-29)


### Dependencies

* update dependency @hookform/resolvers to v5.5.0 ([#557](https://github.com/mbryantms/folio/issues/557)) ([f623646](https://github.com/mbryantms/folio/commit/f623646f6690abf11b0ef27fb9c0e093a8df20c1))
* update dependency @hookform/resolvers to v5.5.1 ([#563](https://github.com/mbryantms/folio/issues/563)) ([185ff97](https://github.com/mbryantms/folio/commit/185ff97f429f2a58580e97eff33453a92ddcc9bd))
* update dependency @hookform/resolvers to v5.5.7 ([#564](https://github.com/mbryantms/folio/issues/564)) ([a3c53dc](https://github.com/mbryantms/folio/commit/a3c53dcc0c0fd468abc599da7c7d7ef5f4bdd454))
* update dependency @playwright/test to v1.62.0 ([#554](https://github.com/mbryantms/folio/issues/554)) ([16138a1](https://github.com/mbryantms/folio/commit/16138a1274b409468050ccc41da72bf93280c52e))
* update dependency lucide-react to v1.27.0 ([#562](https://github.com/mbryantms/folio/issues/562)) ([8ee7801](https://github.com/mbryantms/folio/commit/8ee7801b08df52bd8553e5e799ef5b9e08574ac0))
* update dependency postcss to v8.5.23 ([#552](https://github.com/mbryantms/folio/issues/552)) ([2cc2835](https://github.com/mbryantms/folio/commit/2cc283576d3b4a82980e67f44fb9c78c817edc29))
* update dependency postcss@&lt;8.5.10 to v8.5.23 ([#553](https://github.com/mbryantms/folio/issues/553)) ([10885e8](https://github.com/mbryantms/folio/commit/10885e8e9788c5a05337d369012b21a52cf31a70))
* update dependency react-hook-form to v7.83.0 ([#556](https://github.com/mbryantms/folio/issues/556)) ([18135dd](https://github.com/mbryantms/folio/commit/18135dd9367903ec5eacdc81c1a33532712cce5a))
* update dependency recharts to v3.10.1 ([#560](https://github.com/mbryantms/folio/issues/560)) ([f69808e](https://github.com/mbryantms/folio/commit/f69808ef9412cf30445030463407d7ba7158306b))
* update docker/login-action digest to 371161b ([#558](https://github.com/mbryantms/folio/issues/558)) ([95f9859](https://github.com/mbryantms/folio/commit/95f9859da1e50048aefd8d3adbe1f15d52366118))
* update nextjs monorepo to v16.2.12 ([#561](https://github.com/mbryantms/folio/issues/561)) ([2e5a86d](https://github.com/mbryantms/folio/commit/2e5a86da8abdeabd22a51b71e19ed484532611f9))
* update pnpm to v11.17.0 ([#549](https://github.com/mbryantms/folio/issues/549)) ([57178cd](https://github.com/mbryantms/folio/commit/57178cd397e676779635364c20f191a49f54b32f))
* update radix-ui ([#540](https://github.com/mbryantms/folio/issues/540)) ([825485a](https://github.com/mbryantms/folio/commit/825485ae322bfcc9657b9529b4c58ee8982c2e71))
* update radix-ui ([#555](https://github.com/mbryantms/folio/issues/555)) ([e6c388d](https://github.com/mbryantms/folio/commit/e6c388dfd2adbe4ba93e845da2a22d149f830099))
* update rust crate base64 to 0.23 ([#547](https://github.com/mbryantms/folio/issues/547)) ([b6068c5](https://github.com/mbryantms/folio/commit/b6068c56e2727efd4c2e4fdcb74cde3b011151fd))
* update rust crate jsonwebtoken to v11 ([#551](https://github.com/mbryantms/folio/issues/551)) ([827fef0](https://github.com/mbryantms/folio/commit/827fef01c952f352b6ecea8cdd38c1041c847301))
* update taiki-e/install-action digest to 18b1216 ([#559](https://github.com/mbryantms/folio/issues/559)) ([b4972d4](https://github.com/mbryantms/folio/commit/b4972d4a50a1f8ddbaa156bd291777262acef9a4))

## [0.27.0](https://github.com/mbryantms/folio/compare/v0.26.18...v0.27.0) (2026-07-26)


### Added

* **rails:** issue-level "New issues" home rail with per-series cap ([#545](https://github.com/mbryantms/folio/issues/545)) ([59ca94b](https://github.com/mbryantms/folio/commit/59ca94b920722a86c5c644a1a13112d62b22c279))


### Fixed

* **web:** dialog width overrides must be sm:-prefixed to beat the base sm:max-w-lg ([#548](https://github.com/mbryantms/folio/issues/548)) ([f62fddc](https://github.com/mbryantms/folio/commit/f62fddc386ba1cfaeabac8a5e9a627c4efcce10a))


### Dependencies

* update dependency lucide-react to v1.26.0 ([#542](https://github.com/mbryantms/folio/issues/542)) ([3f324de](https://github.com/mbryantms/folio/commit/3f324de3af5442b16dab0dcc6ebed8e737f8b64e))
* update dependency next-intl to v4.13.4 ([#546](https://github.com/mbryantms/folio/issues/546)) ([4b37ba4](https://github.com/mbryantms/folio/commit/4b37ba4b5be9e50838b13b0862e591bf1000fd02))
* update taiki-e/install-action digest to 41049aa ([#544](https://github.com/mbryantms/folio/issues/544)) ([990deee](https://github.com/mbryantms/folio/commit/990deeefe483959b2b62c709d1389d998c8403a4))

## [0.26.18](https://github.com/mbryantms/folio/compare/v0.26.17...v0.26.18) (2026-07-26)


### Fixed

* **pwa:** dark status-bar dressing on iPad — theme-cookie-driven theme-color + reader override ([#541](https://github.com/mbryantms/folio/issues/541)) ([7cfeca2](https://github.com/mbryantms/folio/commit/7cfeca25113b5ed3c7fc9bc2fc77c90178ed2ac6))


### Dependencies

* update pnpm to v11.16.0 ([#538](https://github.com/mbryantms/folio/issues/538)) ([5e6cde7](https://github.com/mbryantms/folio/commit/5e6cde706e754d1bce8518277074307eeb86b06a))

## [0.26.17](https://github.com/mbryantms/folio/compare/v0.26.16...v0.26.17) (2026-07-25)


### Dependencies

* update dependency @serwist/cli to v9.5.12 ([#530](https://github.com/mbryantms/folio/issues/530)) ([d11906c](https://github.com/mbryantms/folio/commit/d11906c07e6cd91c58eecfb28822ab49c2119683))
* update dependency @serwist/next to v9.5.12 ([#531](https://github.com/mbryantms/folio/issues/531)) ([b8ec0b1](https://github.com/mbryantms/folio/commit/b8ec0b14b3325e66c70618119e17bfeb4352fafc))
* update dependency @serwist/window to v9.5.12 ([#532](https://github.com/mbryantms/folio/issues/532)) ([cdccc5a](https://github.com/mbryantms/folio/commit/cdccc5a96fc9f3c59d1cf2ddfcb5bd15d5e76491))
* update dependency @tanstack/react-virtual to v3.14.8 ([#536](https://github.com/mbryantms/folio/issues/536)) ([b37ef1b](https://github.com/mbryantms/folio/commit/b37ef1b7a895adf3914591796279d64bc00c722e))
* update dependency @vitejs/plugin-react to v6.0.4 ([#528](https://github.com/mbryantms/folio/issues/528)) ([7a0c5af](https://github.com/mbryantms/folio/commit/7a0c5af53e8a96009c3c023fae75e7151b13d62d))
* update dependency postcss to v8.5.22 ([#534](https://github.com/mbryantms/folio/issues/534)) ([0f67bdb](https://github.com/mbryantms/folio/commit/0f67bdb4d1e4f0598023dfbe60970c3ff423e735))
* update dependency postcss@&lt;8.5.10 to v8.5.22 ([#535](https://github.com/mbryantms/folio/issues/535)) ([64d32f3](https://github.com/mbryantms/folio/commit/64d32f3b9017887e2614f028b4ab044ea334df45))
* update dependency serwist to v9.5.12 ([#533](https://github.com/mbryantms/folio/issues/533)) ([c8c2065](https://github.com/mbryantms/folio/commit/c8c206572df2ac0e80b4167c38b573dada5c3021))
* update rust crate fast_image_resize to v6.1.0 ([#525](https://github.com/mbryantms/folio/issues/525)) ([2c45d01](https://github.com/mbryantms/folio/commit/2c45d01b3d3d0308faab74b763da4df871ac03a4))
* update rust crate libc to v0.2.189 ([#524](https://github.com/mbryantms/folio/issues/524)) ([972dd4e](https://github.com/mbryantms/folio/commit/972dd4e3816fcc033488fdd9cd9e5a1dfc04a952))
* update rust crate syn to v3.0.3 ([#527](https://github.com/mbryantms/folio/issues/527)) ([0bc88b4](https://github.com/mbryantms/folio/commit/0bc88b4d830835c17c9d0d054a2348a90b57414e))
* update taiki-e/install-action digest to 3d7d7cd ([#529](https://github.com/mbryantms/folio/issues/529)) ([6744725](https://github.com/mbryantms/folio/commit/67447256052451db43a200fc7bb1b870f4162a0f))

## [0.26.16](https://github.com/mbryantms/folio/compare/v0.26.15...v0.26.16) (2026-07-24)


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.59 ([#511](https://github.com/mbryantms/folio/issues/511)) ([2e3cdd2](https://github.com/mbryantms/folio/commit/2e3cdd272d11e614d5780ac2a45a7d4810dcb1af))
* update dependency @tanstack/react-query to v5.101.4 ([#519](https://github.com/mbryantms/folio/issues/519)) ([f84a9e6](https://github.com/mbryantms/folio/commit/f84a9e62342c5c2c32d72a98ee6cb63b0ce7c141))
* update dependency next-intl to v4.13.3 ([#518](https://github.com/mbryantms/folio/issues/518)) ([66e7ac1](https://github.com/mbryantms/folio/commit/66e7ac12f9617ddaa0fd189800d10fd1edfed50e))
* update dependency postcss to v8.5.21 ([#514](https://github.com/mbryantms/folio/issues/514)) ([76900ad](https://github.com/mbryantms/folio/commit/76900adf493413c8d036c669d2bf10790b621554))
* update dependency postcss@&lt;8.5.10 to v8.5.21 ([#515](https://github.com/mbryantms/folio/issues/515)) ([4adeaeb](https://github.com/mbryantms/folio/commit/4adeaeb76711d6fa73746fe9da4fb1ba58591f2b))
* update dependency prettier to v3.9.6 ([#513](https://github.com/mbryantms/folio/issues/513)) ([4e37ff2](https://github.com/mbryantms/folio/commit/4e37ff2ce8a1eb72bb5901d9911576c533fd05a8))
* update dependency recharts to v3.10.0 ([#509](https://github.com/mbryantms/folio/issues/509)) ([6bb4e0d](https://github.com/mbryantms/folio/commit/6bb4e0d894a98d17cc57bb56962a0fb150e970b6))
* update docker/login-action digest to abd2ef4 ([#517](https://github.com/mbryantms/folio/issues/517)) ([083b165](https://github.com/mbryantms/folio/commit/083b165794e17b435803b92a02158463712fddbb))
* update react + react-dom to v19.2.8 in lockstep ([#523](https://github.com/mbryantms/folio/issues/523)) ([683bb10](https://github.com/mbryantms/folio/commit/683bb107d9769a1ccd4ae2963ceb9776b8b030a1))
* update rust crate libc to v0.2.188 ([#512](https://github.com/mbryantms/folio/issues/512)) ([3c43b00](https://github.com/mbryantms/folio/commit/3c43b0074bec81ebce99b495afaa5e6e3d7bdb32))
* update rust crate tokio-util to v0.7.19 ([#516](https://github.com/mbryantms/folio/issues/516)) ([7878d33](https://github.com/mbryantms/folio/commit/7878d33808d8f9943af506c741ecd0dba11b661a))

## [0.26.15](https://github.com/mbryantms/folio/compare/v0.26.14...v0.26.15) (2026-07-23)


### Dependencies

* update dependency @tanstack/react-query to v5.101.3 ([#504](https://github.com/mbryantms/folio/issues/504)) ([a5b9dc3](https://github.com/mbryantms/folio/commit/a5b9dc3b04a164e154299e6e385c3c5dac1121fd))
* update dependency @tanstack/react-virtual to v3.14.7 ([#503](https://github.com/mbryantms/folio/issues/503)) ([0ce4f4b](https://github.com/mbryantms/folio/commit/0ce4f4ba81a1b781441be1c3e052544eff042409))
* update docker/login-action digest to 06fb636 ([#507](https://github.com/mbryantms/folio/issues/507)) ([1522866](https://github.com/mbryantms/folio/commit/15228660a34e4e062ab86039a382962335824dee))
* update nextjs monorepo to v16.2.11 ([#499](https://github.com/mbryantms/folio/issues/499)) ([c335690](https://github.com/mbryantms/folio/commit/c335690f5b5281058d83e9e59f2427555f02c592))
* update pnpm to v11.15.1 ([#495](https://github.com/mbryantms/folio/issues/495)) ([b72837d](https://github.com/mbryantms/folio/commit/b72837d458909e95d3aecec2383274e6b046b0c3))
* update radix-ui ([#498](https://github.com/mbryantms/folio/issues/498)) ([16d8b64](https://github.com/mbryantms/folio/commit/16d8b64034e3b6bcf5413f7874d15b14002ad6fa))
* update rust crate hyper to v1.11.0 ([#506](https://github.com/mbryantms/folio/issues/506)) ([d321aab](https://github.com/mbryantms/folio/commit/d321aabc066f55bb897dedc57fa324202979b80b))
* update rust crate serde_json to v1.0.151 ([#501](https://github.com/mbryantms/folio/issues/501)) ([3c8fee1](https://github.com/mbryantms/folio/commit/3c8fee105418c90d86d777348fe663e11ecf6600))
* update rust crate syn to v3.0.1 ([#497](https://github.com/mbryantms/folio/issues/497)) ([e2081bb](https://github.com/mbryantms/folio/commit/e2081bb9e4e4adac7232f0a94a922d9d11e83bbb))
* update rust crate syn to v3.0.2 ([#500](https://github.com/mbryantms/folio/issues/500)) ([7b7faec](https://github.com/mbryantms/folio/commit/7b7faecf5bed50d6616710abd4bfe104edd73133))
* update rust crate time to v0.3.54 ([#502](https://github.com/mbryantms/folio/issues/502)) ([ec36710](https://github.com/mbryantms/folio/commit/ec367100586372ddcec3d3f14d561e1d293eb2dd))
* update rust crate tokio to v1.53.1 ([#508](https://github.com/mbryantms/folio/issues/508)) ([931a8c3](https://github.com/mbryantms/folio/commit/931a8c39a6a1832e5b0d27dc0cd534d13c02380d))
* update taiki-e/install-action digest to 7572810 ([#505](https://github.com/mbryantms/folio/issues/505)) ([8126ba5](https://github.com/mbryantms/folio/commit/8126ba59b623afcb76af0a482a0ee645dbe23ed1))

## [0.26.14](https://github.com/mbryantms/folio/compare/v0.26.13...v0.26.14) (2026-07-22)


### Fixed

* **deps:** clear pnpm audit high — sharp override to 0.35.3 (libvips CVEs) ([#494](https://github.com/mbryantms/folio/issues/494)) ([683b73c](https://github.com/mbryantms/folio/commit/683b73cf013abfc1ec6ea62782174b43e8bef2a1))
* **deps:** clear pnpm audit highs — brace-expansion float + js-yaml override widen ([#480](https://github.com/mbryantms/folio/issues/480)) ([1611ea0](https://github.com/mbryantms/folio/commit/1611ea02241303656840fa3c4cb8b204c40a6339))


### Dependencies

* update dependency postcss to v8.5.20 ([#491](https://github.com/mbryantms/folio/issues/491)) ([3c457c7](https://github.com/mbryantms/folio/commit/3c457c7dff5fe6983f4ddc149189b44fb27c97ac))
* update dependency postcss@&lt;8.5.10 to v8.5.20 ([#492](https://github.com/mbryantms/folio/issues/492)) ([1163824](https://github.com/mbryantms/folio/commit/11638249450de18669a342bf027d7886d5f32a88))
* update dependency react-hook-form to v7.82.0 ([#479](https://github.com/mbryantms/folio/issues/479)) ([ad27646](https://github.com/mbryantms/folio/commit/ad27646eb673139f798f926be6f29d56e1e25179))
* update pnpm to v11.14.0 ([#478](https://github.com/mbryantms/folio/issues/478)) ([cc297c9](https://github.com/mbryantms/folio/commit/cc297c975683aa2ccdd91f7f30f0d8ee066095bc))
* update pnpm to v11.15.0 ([#483](https://github.com/mbryantms/folio/issues/483)) ([b0b51bc](https://github.com/mbryantms/folio/commit/b0b51bc41a8275068562f32045f3a9b0ad6412b7))
* update rust crate anyhow to v1.0.104 ([#484](https://github.com/mbryantms/folio/issues/484)) ([d8fddb8](https://github.com/mbryantms/folio/commit/d8fddb87c38202a8844370e7813c9ba18172925a))
* update rust crate async-trait to v0.1.91 ([#486](https://github.com/mbryantms/folio/issues/486)) ([3ac6911](https://github.com/mbryantms/folio/commit/3ac691178f029af9bd47b14f685f930a8c372f9f))
* update rust crate futures to v0.3.33 ([#482](https://github.com/mbryantms/folio/issues/482)) ([f698375](https://github.com/mbryantms/folio/commit/f698375701100083dff41c74ac086e1e49257749))
* update rust crate proc-macro2 to v1.0.107 ([#489](https://github.com/mbryantms/folio/issues/489)) ([6aa20af](https://github.com/mbryantms/folio/commit/6aa20af82f3013c8b88002b07220c47927ac8017))
* update rust crate quote to v1.0.47 ([#490](https://github.com/mbryantms/folio/issues/490)) ([8feaa7c](https://github.com/mbryantms/folio/commit/8feaa7ca4b6c53a0e006bf45724dd28aa047d3c9))
* update rust crate serde to v1.0.229 ([#488](https://github.com/mbryantms/folio/issues/488)) ([87ceede](https://github.com/mbryantms/folio/commit/87ceede3013ca5c8e05fc715af0fb3b413f22720))
* update rust crate syn to v3 ([#485](https://github.com/mbryantms/folio/issues/485)) ([836e7ee](https://github.com/mbryantms/folio/commit/836e7ee31bee7b289a05b90dbb5af13e945a6b82))
* update rust crate thiserror to v2.0.19 ([#487](https://github.com/mbryantms/folio/issues/487)) ([f2f80b1](https://github.com/mbryantms/folio/commit/f2f80b1a483fccc991e217983c33f2d61e34edd2))
* update taiki-e/install-action digest to c44f6b0 ([#493](https://github.com/mbryantms/folio/issues/493)) ([2a0b139](https://github.com/mbryantms/folio/commit/2a0b139a1cf1030beb766cecfebb35f5fa6bb75c))

## [0.26.13](https://github.com/mbryantms/folio/compare/v0.26.12...v0.26.13) (2026-07-20)


### Dependencies

* bump sea-orm to 2.0 (sea-query 1.0, sqlx 0.9) ([#475](https://github.com/mbryantms/folio/issues/475)) ([9be0ffe](https://github.com/mbryantms/folio/commit/9be0ffe066ad766fdd36fbdd83061eee682192f6))
* rust-crypto to digest-0.11 line (rand 0.10, hmac 0.13, sha2 0.11, chacha20poly1305 0.11) ([#476](https://github.com/mbryantms/folio/issues/476)) ([6111a30](https://github.com/mbryantms/folio/commit/6111a30c046ac15e96a49959a52a6a4d539436d7))
* update actions/checkout digest to 3d3c42e ([#474](https://github.com/mbryantms/folio/issues/474)) ([25715a0](https://github.com/mbryantms/folio/commit/25715a06040e3ebddedca40b1f93440e1df8470b))
* update dependency @scalar/api-reference-react to v0.9.58 ([#470](https://github.com/mbryantms/folio/issues/470)) ([489e23d](https://github.com/mbryantms/folio/commit/489e23d5c2fa7cb0d62e9b22d684ea20888fba8f))
* update dependency lucide-react to v1.25.0 ([#471](https://github.com/mbryantms/folio/issues/471)) ([2bc8a29](https://github.com/mbryantms/folio/commit/2bc8a2945c0c87b78da27e318f25b1a5af891c07))
* update dependency vite to v8.1.5 ([#466](https://github.com/mbryantms/folio/issues/466)) ([21a8abc](https://github.com/mbryantms/folio/commit/21a8abc6a02cbaaa19b26797a62e06538d9234f0))
* update rust crate tokio to v1.52.4 ([#469](https://github.com/mbryantms/folio/issues/469)) ([c6a17b1](https://github.com/mbryantms/folio/commit/c6a17b10b899fe2867fee7d800e692f7987cf6d5))
* update rust crate tokio to v1.53.0 ([#472](https://github.com/mbryantms/folio/issues/472)) ([c302db8](https://github.com/mbryantms/folio/commit/c302db87d5a5fccf3ad02c64f7f991d314a5ed7a))
* update taiki-e/install-action digest to a6b2e2d ([#473](https://github.com/mbryantms/folio/issues/473)) ([32eea50](https://github.com/mbryantms/folio/commit/32eea508fe2cfd9c3db583be1c6ea2151ca8165e))
* update tailwindcss monorepo to v4.3.3 ([#468](https://github.com/mbryantms/folio/issues/468)) ([533a3a1](https://github.com/mbryantms/folio/commit/533a3a1e704bc455f769f64d4731f0f24772c9c7))

## [0.26.12](https://github.com/mbryantms/folio/compare/v0.26.11...v0.26.12) (2026-07-19)


### Dependencies

* update actions/setup-node action to v7 ([#457](https://github.com/mbryantms/folio/issues/457)) ([a9a1d86](https://github.com/mbryantms/folio/commit/a9a1d861797b9433c6b45e17d270e72cf9393682))
* update actions/setup-node digest to 2499707 ([#444](https://github.com/mbryantms/folio/issues/444)) ([55dd4b8](https://github.com/mbryantms/folio/commit/55dd4b8d998b898bd9e0ff023addc63c5b675bf8))
* update dependency @scalar/api-reference-react to v0.9.56 ([#460](https://github.com/mbryantms/folio/issues/460)) ([4d8cfb4](https://github.com/mbryantms/folio/commit/4d8cfb4dfc709773d3fb997fa647c24cc462dc82))
* update dependency @tanstack/react-virtual to v3.14.6 ([#450](https://github.com/mbryantms/folio/issues/450)) ([e488909](https://github.com/mbryantms/folio/commit/e4889097cf414561cd5362ab61e66d3fa7e370aa))
* update dependency cron-parser to v5.6.2 ([#453](https://github.com/mbryantms/folio/issues/453)) ([093598b](https://github.com/mbryantms/folio/commit/093598b3b183831705a4b84da08be8ca290ccff3))
* update dependency eslint to v9.39.5 ([#443](https://github.com/mbryantms/folio/issues/443)) ([1013f9e](https://github.com/mbryantms/folio/commit/1013f9e1a31388228006cd181b6b6170bc0c786b))
* update dependency postcss to v8.5.17 ([#446](https://github.com/mbryantms/folio/issues/446)) ([6ba86ba](https://github.com/mbryantms/folio/commit/6ba86bad4a86e65df390999ccce215c20f8de869))
* update dependency postcss to v8.5.18 ([#451](https://github.com/mbryantms/folio/issues/451)) ([365ed48](https://github.com/mbryantms/folio/commit/365ed48a0001daa6b62c18cdd2735dbb7074ed32))
* update dependency postcss to v8.5.19 ([#454](https://github.com/mbryantms/folio/issues/454)) ([ab1af4a](https://github.com/mbryantms/folio/commit/ab1af4adfa1ea55f63ecb04d0bad380b7b5577d5))
* update dependency postcss@&lt;8.5.10 to v8.5.17 ([#447](https://github.com/mbryantms/folio/issues/447)) ([86b2b65](https://github.com/mbryantms/folio/commit/86b2b6520d1dc9e2dacd5dfd03d8c23fe53278c8))
* update dependency postcss@&lt;8.5.10 to v8.5.18 ([#452](https://github.com/mbryantms/folio/issues/452)) ([d3d6234](https://github.com/mbryantms/folio/commit/d3d6234f7fbc6a27bd547aba16d939dd0ae930bd))
* update dependency postcss@&lt;8.5.10 to v8.5.19 ([#455](https://github.com/mbryantms/folio/issues/455)) ([ff1d29b](https://github.com/mbryantms/folio/commit/ff1d29bf80f075f1108c6cdf988d55f9fd3dfd14))
* update dependency prettier-plugin-tailwindcss to v0.8.1 ([#461](https://github.com/mbryantms/folio/issues/461)) ([4760599](https://github.com/mbryantms/folio/commit/476059975924429a01897ce640a2b89ea125b248))
* update pnpm to v11.12.0 ([#448](https://github.com/mbryantms/folio/issues/448)) ([7afd157](https://github.com/mbryantms/folio/commit/7afd15723db54f1525e9f4c2cafb8fda399bef43))
* update rust crate globset to v0.4.19 ([#463](https://github.com/mbryantms/folio/issues/463)) ([3997639](https://github.com/mbryantms/folio/commit/3997639de6ef4ebae02ad4ba213360b14a9c6add))
* update rust crate infer to 0.22 ([#462](https://github.com/mbryantms/folio/issues/462)) ([dd7dae0](https://github.com/mbryantms/folio/commit/dd7dae0723240194d15061a82ffd63b8b2d14c05))
* update rust crate syn to v2.0.119 ([#459](https://github.com/mbryantms/folio/issues/459)) ([3e25d07](https://github.com/mbryantms/folio/commit/3e25d07d0ac9b4c9eaac62a9ff748dfd310040fe))
* update rust crate uuid to v1.23.5 ([#449](https://github.com/mbryantms/folio/issues/449)) ([3cd0457](https://github.com/mbryantms/folio/commit/3cd04574cba0eb806ffd25ebf7ffe920d458341d))
* update rust crate uuid to v1.24.0 ([#464](https://github.com/mbryantms/folio/issues/464)) ([473a0a9](https://github.com/mbryantms/folio/commit/473a0a9d7d0ec6cd4e2478c02957eb48b08022f5))
* update rust to v1.97.1 ([#465](https://github.com/mbryantms/folio/issues/465)) ([9d23429](https://github.com/mbryantms/folio/commit/9d23429a40f8df82231b7b366401410525cb4f0b))
* update taiki-e/install-action digest to 07b4745 ([#458](https://github.com/mbryantms/folio/issues/458)) ([61b8044](https://github.com/mbryantms/folio/commit/61b8044af1113b54e03dc6792d2b9b7e2e8847e5))
* update taiki-e/install-action digest to ed67fa3 ([#456](https://github.com/mbryantms/folio/issues/456)) ([0fba6d3](https://github.com/mbryantms/folio/commit/0fba6d361b4212dab31440ed4aaf410f1cebc4fe))

## [0.26.11](https://github.com/mbryantms/folio/compare/v0.26.10...v0.26.11) (2026-07-13)


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.54 ([#427](https://github.com/mbryantms/folio/issues/427)) ([8c73617](https://github.com/mbryantms/folio/commit/8c7361762a10da64f193c278fb12299c5abc0e74))
* update dependency @types/node to v24.13.3 ([#426](https://github.com/mbryantms/folio/issues/426)) ([e4c4c7a](https://github.com/mbryantms/folio/commit/e4c4c7aeb7ef2e4fe9e221a2afa9ccfa38958c81))
* update dependency lucide-react to v1.24.0 ([#433](https://github.com/mbryantms/folio/issues/433)) ([2dda5a2](https://github.com/mbryantms/folio/commit/2dda5a22269777fbd356613c459d67b578d42072))
* update dependency next-intl to v4.13.2 ([#437](https://github.com/mbryantms/folio/issues/437)) ([e5ab7b6](https://github.com/mbryantms/folio/commit/e5ab7b67b3535b0b66f6fe3cbce07bf5cfe18fbb))
* update dependency prettier to v3.9.5 ([#434](https://github.com/mbryantms/folio/issues/434)) ([5a50970](https://github.com/mbryantms/folio/commit/5a50970ca3f2093e52cfe28295988c15c06d9555))
* update dependency vite to v8.1.4 ([#430](https://github.com/mbryantms/folio/issues/430)) ([88c8cfc](https://github.com/mbryantms/folio/commit/88c8cfc7e3ac514601873ac17e6c2b18b86165b8))
* update dependency vitest to v4.1.10 ([#419](https://github.com/mbryantms/folio/issues/419)) ([5382150](https://github.com/mbryantms/folio/commit/538215025cf102e80273588be9675368594c2699))
* update embarkstudios/cargo-deny-action digest to 6f99e34 ([#438](https://github.com/mbryantms/folio/issues/438)) ([c09661e](https://github.com/mbryantms/folio/commit/c09661e237b9073b51645505095ff0364dae3bbb))
* update pnpm to v11.11.0 ([#435](https://github.com/mbryantms/folio/issues/435)) ([b44c2fc](https://github.com/mbryantms/folio/commit/b44c2fcf038eb1ee31fdd2a4daa4ac8bff6e98e1))
* update radix-ui ([#423](https://github.com/mbryantms/folio/issues/423)) ([8c9426f](https://github.com/mbryantms/folio/commit/8c9426f53560097d87e3318ddd451e7755ec06c9))
* update rust crate ed25519-dalek to v3 ([#422](https://github.com/mbryantms/folio/issues/422)) ([1f3e7a0](https://github.com/mbryantms/folio/commit/1f3e7a084ee4ebfdbb0bf05244e0f307ae6d5dec))
* update rust crate lru to v0.18.1 ([#432](https://github.com/mbryantms/folio/issues/432)) ([2edcd6a](https://github.com/mbryantms/folio/commit/2edcd6a3125d4b32ba128571baf863d931cdeae0))
* update rust crate tesseract-rs to 0.3 ([#425](https://github.com/mbryantms/folio/issues/425)) ([fada7fa](https://github.com/mbryantms/folio/commit/fada7fa8e65c9fa09f9d611590f308d340fdd4d7))
* update rust-toolchain ([#429](https://github.com/mbryantms/folio/issues/429)) ([c18ccfc](https://github.com/mbryantms/folio/commit/c18ccfc42dcab1ac10d0a15d3d25138ab7175877))
* update softprops/action-gh-release digest to 3d0d988 ([#439](https://github.com/mbryantms/folio/issues/439)) ([d7c3f8d](https://github.com/mbryantms/folio/commit/d7c3f8d8aab8463abd600da4252022305f746163))
* update taiki-e/install-action digest to 2ca9b94 ([#424](https://github.com/mbryantms/folio/issues/424)) ([ea633c0](https://github.com/mbryantms/folio/commit/ea633c06b2dfbcac299907f77fb7959cd39247b3))
* update taiki-e/install-action digest to 43aecc8 ([#431](https://github.com/mbryantms/folio/issues/431)) ([c88f9c1](https://github.com/mbryantms/folio/commit/c88f9c13558fc4509f1acc2db66aa0431a547da3))
* update taiki-e/install-action digest to 5ebac0d ([#418](https://github.com/mbryantms/folio/issues/418)) ([28b26e0](https://github.com/mbryantms/folio/commit/28b26e023a1e1c9915809a31d3c04808ee80f8ba))
* update taiki-e/install-action digest to c7eb173 ([#421](https://github.com/mbryantms/folio/issues/421)) ([91666c9](https://github.com/mbryantms/folio/commit/91666c9de91053cb0badef087cf6a55099af661f))

## [0.26.10](https://github.com/mbryantms/folio/compare/v0.26.9...v0.26.10) (2026-07-08)


### Dependencies

* lock file maintenance ([#408](https://github.com/mbryantms/folio/issues/408)) ([df9be20](https://github.com/mbryantms/folio/commit/df9be20b5c18a66b0f6e5d9165eb337d4d992620))
* update dependency react-hook-form to v7.81.0 ([#417](https://github.com/mbryantms/folio/issues/417)) ([32c42be](https://github.com/mbryantms/folio/commit/32c42bee7520c3496840e201ba990efe50c5ebd7))
* update dependency recharts to v3.9.2 ([#414](https://github.com/mbryantms/folio/issues/414)) ([01f5e23](https://github.com/mbryantms/folio/commit/01f5e237c1f4c09efead5fa5da911f44d5f30273))
* update pnpm to v11.10.0 ([#416](https://github.com/mbryantms/folio/issues/416)) ([5147d71](https://github.com/mbryantms/folio/commit/5147d7199e32d834b34cb8444e0010ea96c61515))
* update taiki-e/install-action digest to 5041467 ([#413](https://github.com/mbryantms/folio/issues/413)) ([a9f1de9](https://github.com/mbryantms/folio/commit/a9f1de93ad8e08ec87f220794f57828d721d9361))

## [0.26.9](https://github.com/mbryantms/folio/compare/v0.26.8...v0.26.9) (2026-07-06)


### Fixed

* **compose:** mount postgres 18 volumes at /var/lib/postgresql ([#412](https://github.com/mbryantms/folio/issues/412)) ([0c25bde](https://github.com/mbryantms/folio/commit/0c25bdee1cd4ac19e846b4fdbbe86683c0cf9ec5))
* **web:** unify series-card title size with issue-card family ([#410](https://github.com/mbryantms/folio/issues/410)) ([78b53a2](https://github.com/mbryantms/folio/commit/78b53a25a304a61ac0d4ab11322b3ab8e7dc920c))


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.53 ([#409](https://github.com/mbryantms/folio/issues/409)) ([05a7541](https://github.com/mbryantms/folio/commit/05a754111a8646088acd80e42a132fc2bce7a812))

## [0.26.8](https://github.com/mbryantms/folio/compare/v0.26.7...v0.26.8) (2026-07-06)


### Fixed

* **metadata:** series-scope apply persists series-row scalars on the writeback path ([#406](https://github.com/mbryantms/folio/issues/406)) ([0e53527](https://github.com/mbryantms/folio/commit/0e535277440f70048698c8b0a55c0251d1eb355b))

## [0.26.7](https://github.com/mbryantms/folio/compare/v0.26.6...v0.26.7) (2026-07-06)


### Fixed

* **cbl:** Up Next walks entry pages before scrolling on long lists ([#404](https://github.com/mbryantms/folio/issues/404)) ([1fa9fe2](https://github.com/mbryantms/folio/commit/1fa9fe2fea9d2168395b7a702c86a48db8402a01))


### Dependencies

* update dependency @scalar/api-reference-react to v0.9.52 ([#405](https://github.com/mbryantms/folio/issues/405)) ([5555b4b](https://github.com/mbryantms/folio/commit/5555b4b3663c2d47ba53fdced770808a4a9856a8))
* update taiki-e/install-action digest to 4684b84 ([#402](https://github.com/mbryantms/folio/issues/402)) ([e302581](https://github.com/mbryantms/folio/commit/e3025811072def1547770d0832404e62937f2e66))

## [0.26.6](https://github.com/mbryantms/folio/compare/v0.26.5...v0.26.6) (2026-07-05)


### Fixed

* **pwa:** per-open stamp so editor tiles defeat not-yet-activated workers ([#399](https://github.com/mbryantms/folio/issues/399)) ([f4ed93a](https://github.com/mbryantms/folio/commit/f4ed93afa1cd74fefcde75f57753ceca7df16be5))


### Dependencies

* update nextjs monorepo to v16.2.10 ([#400](https://github.com/mbryantms/folio/issues/400)) ([247d576](https://github.com/mbryantms/folio/commit/247d5762d4e411a132615bc2bae1a4b1fe0c2ec5))

## [0.26.5](https://github.com/mbryantms/folio/compare/v0.26.4...v0.26.5) (2026-07-04)


### Fixed

* **archive-edit:** apply EXIF orientation at decode + stop dropping busy edits ([#396](https://github.com/mbryantms/folio/issues/396)) ([b7a4a49](https://github.com/mbryantms/folio/commit/b7a4a4900a43ffda213ea063e836950fede45314))
* **pwa:** editor tiles bypass the service worker instead of nonce-busting ([#398](https://github.com/mbryantms/folio/issues/398)) ([6f978da](https://github.com/mbryantms/folio/commit/6f978daf7583f7ffef8f61788c4ec24247e8c9ca))

## [0.26.4](https://github.com/mbryantms/folio/compare/v0.26.3...v0.26.4) (2026-07-04)


### Fixed

* **pwa:** stop the service worker from re-serving pre-fix stale thumbnails ([#395](https://github.com/mbryantms/folio/issues/395)) ([d1528a8](https://github.com/mbryantms/folio/commit/d1528a8129ced1100a19ba278edc1ade28df9608))


### Dependencies

* update dependency lucide-react to v1.23.0 ([#393](https://github.com/mbryantms/folio/issues/393)) ([ebf128e](https://github.com/mbryantms/folio/commit/ebf128e908ed9b3f9798791773682f89dbc4adf3))

## [0.26.3](https://github.com/mbryantms/folio/compare/v0.26.2...v0.26.3) (2026-07-04)


### Fixed

* **archive-edit:** correct stale page dims on rescan + version page/thumb URLs ([#391](https://github.com/mbryantms/folio/issues/391)) ([2dcfcf5](https://github.com/mbryantms/folio/commit/2dcfcf55eef4a3b20eb46027e051157151cee3a8))

## [0.26.2](https://github.com/mbryantms/folio/compare/v0.26.1...v0.26.2) (2026-07-04)


### Fixed

* **archive-edit:** stale thumbnails after page edits (server + HTTP caching) ([#390](https://github.com/mbryantms/folio/issues/390)) ([47b351e](https://github.com/mbryantms/folio/commit/47b351ea262651b7c3e1d69b6f3302f0c3666d9a))


### Dependencies

* update radix-ui ([#387](https://github.com/mbryantms/folio/issues/387)) ([b05f95b](https://github.com/mbryantms/folio/commit/b05f95beac4071dfb036f64ec9506d5b99d160da))
* update taiki-e/install-action digest to c93ccc0 ([#389](https://github.com/mbryantms/folio/issues/389)) ([cee86ab](https://github.com/mbryantms/folio/commit/cee86ab5957986afc6730972d20cff788fbf0969))

## [0.26.1](https://github.com/mbryantms/folio/compare/v0.26.0...v0.26.1) (2026-07-03)


### Dependencies

* lock file maintenance ([#386](https://github.com/mbryantms/folio/issues/386)) ([a88bd60](https://github.com/mbryantms/folio/commit/a88bd60bb43a0450bfbdda909b44b5f1388f7d02))
* pin dependencies ([#371](https://github.com/mbryantms/folio/issues/371)) ([854c318](https://github.com/mbryantms/folio/commit/854c3182b3c5f013ca695615f54bc34b7e1a59dd))
* update actions/cache action to v6 ([#375](https://github.com/mbryantms/folio/issues/375)) ([d573b6c](https://github.com/mbryantms/folio/commit/d573b6c6d7fb84260fad2841d60187a043d3e9cf))
* update actions/checkout action to v7 ([#376](https://github.com/mbryantms/folio/issues/376)) ([76852c0](https://github.com/mbryantms/folio/commit/76852c097ab186f19b672f359321d2e6115d1734))
* update dependency @playwright/test to v1.61.1 ([#363](https://github.com/mbryantms/folio/issues/363)) ([492780b](https://github.com/mbryantms/folio/commit/492780b3c05e08a7874fae6f8ca30b1b499f218e))
* update dependency @scalar/api-reference-react to v0.9.50 ([#355](https://github.com/mbryantms/folio/issues/355)) ([ad347c0](https://github.com/mbryantms/folio/commit/ad347c0f2211160d18cb6b396da3f068f943248e))
* update dependency cronstrue to v3.24.0 ([#364](https://github.com/mbryantms/folio/issues/364)) ([1ee00db](https://github.com/mbryantms/folio/commit/1ee00dbfa0c79632cb287f35e1903a2c9c4705a5))
* update dependency js-yaml@&gt;=4.0.0 &lt;4.1.1 to v4.3.0 ([#365](https://github.com/mbryantms/folio/issues/365)) ([4be89ce](https://github.com/mbryantms/folio/commit/4be89cecf3981a7eb061da12e5acd74d63279beb))
* update dependency lucide-react to v1.22.0 ([#366](https://github.com/mbryantms/folio/issues/366)) ([944e36e](https://github.com/mbryantms/folio/commit/944e36e7680b84e1aad8b448644813a0c5c0401a))
* update dependency next-intl to v4.13.1 ([#385](https://github.com/mbryantms/folio/issues/385)) ([a20bbf9](https://github.com/mbryantms/folio/commit/a20bbf9c1831a19e8275cf1432e903d988e32595))
* update dependency postcss to v8.5.16 ([#356](https://github.com/mbryantms/folio/issues/356)) ([cde8401](https://github.com/mbryantms/folio/commit/cde8401b20997406e638ebec45e895df0dc45b5f))
* update dependency postcss@&lt;8.5.10 to v8.5.16 ([#357](https://github.com/mbryantms/folio/issues/357)) ([4d1322b](https://github.com/mbryantms/folio/commit/4d1322bf103b1cf4cf31447ee81499ee9f75c900))
* update dependency prettier to v3.9.4 ([#367](https://github.com/mbryantms/folio/issues/367)) ([54ef3bb](https://github.com/mbryantms/folio/commit/54ef3bb3b4f70a56ad1203f98878d9fc296434d3))
* update dependency recharts to v3.9.1 ([#382](https://github.com/mbryantms/folio/issues/382)) ([97f1cd9](https://github.com/mbryantms/folio/commit/97f1cd951192a69146ecc2240574518d42a3810c))
* update dependency vite to v8.1.1 ([#381](https://github.com/mbryantms/folio/issues/381)) ([e9a94d9](https://github.com/mbryantms/folio/commit/e9a94d9ca64b33fb40ceef5a8d51f73f4ab35572))
* update docker/login-action digest to af1e73f ([#384](https://github.com/mbryantms/folio/issues/384)) ([17c4619](https://github.com/mbryantms/folio/commit/17c4619db686de5ef51b425ad967342585aca727))
* update pnpm to v11.9.0 ([#369](https://github.com/mbryantms/folio/issues/369)) ([9c95327](https://github.com/mbryantms/folio/commit/9c953270f7355d03630c98fb39dca76c2b57999f))
* update rust crate arc-swap to v1.9.2 ([#358](https://github.com/mbryantms/folio/issues/358)) ([baa09c2](https://github.com/mbryantms/folio/commit/baa09c2c24a4f1d0f4079e876ff565f2a75551c3))
* update rust crate log to v0.4.33 ([#359](https://github.com/mbryantms/folio/issues/359)) ([dc02270](https://github.com/mbryantms/folio/commit/dc02270ade6be37721d02c550ce3a76805ce5468))
* update rust crate tower-http to 0.7 ([#372](https://github.com/mbryantms/folio/issues/372)) ([93b02d0](https://github.com/mbryantms/folio/commit/93b02d0513d9770292f92dc221607db50984f904))
* update rust crate zeroize to v1.9.0 ([#373](https://github.com/mbryantms/folio/issues/373)) ([dd6e993](https://github.com/mbryantms/folio/commit/dd6e99386b7320e8c5c832b3cf8f0d3386855e06))
* update rust to v1.96.1 ([#360](https://github.com/mbryantms/folio/issues/360)) ([2a43f0b](https://github.com/mbryantms/folio/commit/2a43f0ba6fe0f6da1585be9c92761be3143fc7b6))
* update tailwindcss monorepo to v4.3.2 ([#361](https://github.com/mbryantms/folio/issues/361)) ([6c880eb](https://github.com/mbryantms/folio/commit/6c880ebaf8504efaf5b0f654f7e8e4597ac095c7))
* update tanstack ([#362](https://github.com/mbryantms/folio/issues/362)) ([e67c392](https://github.com/mbryantms/folio/commit/e67c392c6c738bec5f7c976d49d8fa3a79da3256))

## [0.26.0](https://github.com/mbryantms/folio/compare/v0.25.0...v0.26.0) (2026-07-02)


### Added

* **observability:** wave 1 audit remediation (request-id correlation, panic capture, handler spans, slow-query + pool metrics) ([#332](https://github.com/mbryantms/folio/issues/332)) ([65e512a](https://github.com/mbryantms/folio/commit/65e512a7e9749c7f9c632279ffb8832a2081b522))
* **ux:** mobile polish — dialog bottom sheets + instant reader tap (UX-7, UX-8) ([#342](https://github.com/mbryantms/folio/issues/342)) ([79bcb4f](https://github.com/mbryantms/folio/commit/79bcb4fd26b83f6e16ff72c9b8c0ee6e9f8fdfe1))
* **ux:** wave 4 audit remediation — onboarding, curator workflows, OPDS search paging ([#338](https://github.com/mbryantms/folio/issues/338)) ([749962d](https://github.com/mbryantms/folio/commit/749962d3514a266e47c8dd02637ff29ad995ba8a))


### Fixed

* **observability:** stamp scan events with their batch id + backfill history ([#346](https://github.com/mbryantms/folio/issues/346)) ([8b3c625](https://github.com/mbryantms/folio/commit/8b3c62571eb62736c001bdaa306376f57cf39eef))
* **security:** wave 0 audit remediation (decode caps, session revocation, error hygiene, deps) ([#331](https://github.com/mbryantms/folio/issues/331)) ([990d5e4](https://github.com/mbryantms/folio/commit/990d5e42fb6b6d5f51aa122e230a7471551aed31))


### Changed

* **backend:** wave 2a audit remediation (audit_log index, batched collection add, concurrent issue-detail lookups) ([#334](https://github.com/mbryantms/folio/issues/334)) ([903e47b](https://github.com/mbryantms/folio/commit/903e47b06a197efd8e456740822fab1914d62025))
* **metadata:** single-flight the provider cache (PERF-4) ([#336](https://github.com/mbryantms/folio/issues/336)) ([0cfeae1](https://github.com/mbryantms/folio/commit/0cfeae1fb27be8433a50df9cd36653eb6d6853ec))
* **reader:** reserve page dimensions + race /auth/me (FEP-2, FEP-4) ([#337](https://github.com/mbryantms/folio/issues/337)) ([c14f7b7](https://github.com/mbryantms/folio/commit/c14f7b719f7d3616580a82c5d9e32fa53c2a9613))
* **reader:** width-negotiated page variants with on-disk cache (FEP-1) ([#343](https://github.com/mbryantms/folio/issues/343)) ([17eb602](https://github.com/mbryantms/folio/commit/17eb6024638d2a691f3627bc49e93f0897832c0c))
* **scanner:** gate the post-folder metadata rollup on actual ingest (PERF-2) ([#341](https://github.com/mbryantms/folio/issues/341)) ([69c1f1a](https://github.com/mbryantms/folio/commit/69c1f1a65e08963b0db3d58c57a56bd021238c19))
* **scanner:** wave 2b — batch reconcile queries (PERF-7, PERF-9) ([#335](https://github.com/mbryantms/folio/issues/335)) ([c03ce60](https://github.com/mbryantms/folio/commit/c03ce60a8f9456c7835a1afe6b164fa70b45a787))
* wave 2/3 residue — SW thumb cache, scan-manifest projection, query-count guards (FEP-3, PERF-6, PERF-12) ([#340](https://github.com/mbryantms/folio/issues/340)) ([55414d0](https://github.com/mbryantms/folio/commit/55414d01bfd71e7c2a68517b2b6ccd73f43dc929))

## [0.25.0](https://github.com/mbryantms/folio/compare/v0.24.0...v0.25.0) (2026-06-28)


### Added

* only show the "Appears in" tab when there are appearances ([#327](https://github.com/mbryantms/folio/issues/327)) ([2f05930](https://github.com/mbryantms/folio/commit/2f059305e5bcb108576f917e04ac48ba8403013a))


### Fixed

* make CBL "Search this list" matching case-insensitive and broader ([#328](https://github.com/mbryantms/folio/issues/328)) ([ec6b524](https://github.com/mbryantms/folio/commit/ec6b524930afb2d9e0b5ce1251b3b586f23858f1))
* make user-facing searches case-insensitive and multi-term ([#329](https://github.com/mbryantms/folio/issues/329)) ([af80ba1](https://github.com/mbryantms/folio/commit/af80ba1d9160cb0e3acc85996b6d45f0d2df0fe8))

## [0.24.0](https://github.com/mbryantms/folio/compare/v0.23.2...v0.24.0) (2026-06-28)


### Added

* add "Appears in" tab to issue & series pages ([#324](https://github.com/mbryantms/folio/issues/324)) ([00e87b1](https://github.com/mbryantms/folio/commit/00e87b102ec879b76d8fdaa27daf2551eae4651a))
* reading-list refresh dashboard with review-before-apply ([#325](https://github.com/mbryantms/folio/issues/325)) ([cebc2d4](https://github.com/mbryantms/folio/commit/cebc2d400d7e6e062d138a659ca5233839452aa1))


### Fixed

* keep page-strip thumbs mounted through chrome-hide slide on Tailwind v4 ([#322](https://github.com/mbryantms/folio/issues/322)) ([d69e78d](https://github.com/mbryantms/folio/commit/d69e78da927e0a3f6cf9821c6d882903eb26a38c))
* stop dialog scroll body from clipping focus rings ([#323](https://github.com/mbryantms/folio/issues/323)) ([428f73c](https://github.com/mbryantms/folio/commit/428f73c4e53e0545eb2f931bbac97fae63c03b00))

## [0.23.2](https://github.com/mbryantms/folio/compare/v0.23.1...v0.23.2) (2026-06-28)


### Dependencies

* update dependency cron-parser to v5.6.1 ([#312](https://github.com/mbryantms/folio/issues/312)) ([b720004](https://github.com/mbryantms/folio/commit/b7200043605e25b1a1a152b002ed791e291c0928))

## [0.23.1](https://github.com/mbryantms/folio/compare/v0.23.0...v0.23.1) (2026-06-24)


### Fixed

* **deps:** bump quinn-proto to 0.11.15 (RUSTSEC-2026-0185) ([#302](https://github.com/mbryantms/folio/issues/302)) ([0a3b0f2](https://github.com/mbryantms/folio/commit/0a3b0f23cb55159912282650bcda5fd77f4af0e1))


### Dependencies

* update dependency @axe-core/playwright to v4.12.1 ([#308](https://github.com/mbryantms/folio/issues/308)) ([de9a050](https://github.com/mbryantms/folio/commit/de9a050e06b261143220c72fda4d632e3d38b7eb))
* update dependency @vitejs/plugin-react to v6.0.3 ([#299](https://github.com/mbryantms/folio/issues/299)) ([3c87f74](https://github.com/mbryantms/folio/commit/3c87f743cc3fa5f8914df724e4929755626ab679))
* update dependency cron-parser to v5.6.0 ([#310](https://github.com/mbryantms/folio/issues/310)) ([27d4ead](https://github.com/mbryantms/folio/commit/27d4eadab04d0f7159f099db95b256abe01c44c3))
* update dependency cronstrue to v3.21.0 ([#311](https://github.com/mbryantms/folio/issues/311)) ([12ce676](https://github.com/mbryantms/folio/commit/12ce6764722ceb6f2fb2d10c4c3609ed15238b08))
* update dependency react-hook-form to v7.80.0 ([#313](https://github.com/mbryantms/folio/issues/313)) ([8315f23](https://github.com/mbryantms/folio/commit/8315f2325cd0079d32a002ef8d7b40d7c830d1fe))
* update dependency recharts to v3.9.0 ([#314](https://github.com/mbryantms/folio/issues/314)) ([6b288ca](https://github.com/mbryantms/folio/commit/6b288cac71a4e8c59179f3ab6796e6280351ac44))
* update dependency vite to v8.1.0 ([#315](https://github.com/mbryantms/folio/issues/315)) ([c19243e](https://github.com/mbryantms/folio/commit/c19243e207f5c5d0e5c866fde69af0b6e375b790))
* update docker/dockerfile docker tag to v1.25 ([#318](https://github.com/mbryantms/folio/issues/318)) ([762377f](https://github.com/mbryantms/folio/commit/762377f66ded0269d33b593325f83862026bac12))
* update rust crate quote to v1.0.46 ([#300](https://github.com/mbryantms/folio/issues/300)) ([c49aaae](https://github.com/mbryantms/folio/commit/c49aaaefff76888c810b6abd26b0ec8ef144effa))
* update rust crate syn to v2.0.118 ([#303](https://github.com/mbryantms/folio/issues/303)) ([59931fd](https://github.com/mbryantms/folio/commit/59931fd9f9330b17d480f8a9a763f70393df9daa))
* update rust crate time to v0.3.51 ([#304](https://github.com/mbryantms/folio/issues/304)) ([8fccd6f](https://github.com/mbryantms/folio/commit/8fccd6f75940a6850093385653c1eeec3c6e8ed2))
* update rust crate uuid to v1.23.4 ([#317](https://github.com/mbryantms/folio/issues/317)) ([2165498](https://github.com/mbryantms/folio/commit/216549848e5fd5a7bec98a5887dca15e6fe27211))
* update scalar monorepo ([#305](https://github.com/mbryantms/folio/issues/305)) ([a8108f4](https://github.com/mbryantms/folio/commit/a8108f4790acd388fb4cba0094c30416c8e6bc93))
* update tanstack ([#306](https://github.com/mbryantms/folio/issues/306)) ([f80c53d](https://github.com/mbryantms/folio/commit/f80c53d34f5ea9fcdad0531bc6f2186567b69efe))
* update vitest monorepo ([#307](https://github.com/mbryantms/folio/issues/307)) ([af1a9e4](https://github.com/mbryantms/folio/commit/af1a9e47c4b9fbb5b77a7987acb072bf91859931))

## [0.23.0](https://github.com/mbryantms/folio/compare/v0.22.6...v0.23.0) (2026-06-23)


### Added

* **metadata:** provider series-boundary divergence (split/merged series) ([#296](https://github.com/mbryantms/folio/issues/296)) ([dd9bde8](https://github.com/mbryantms/folio/commit/dd9bde88e8866c2168f160596ff4879c417de13a))

## [0.22.6](https://github.com/mbryantms/folio/compare/v0.22.5...v0.22.6) (2026-06-22)


### Changed

* **rails:** project slim columns for On Deck hydration ([#295](https://github.com/mbryantms/folio/issues/295)) ([5a8c094](https://github.com/mbryantms/folio/commit/5a8c09433dee2da53ca9af02e01e9097bb06665f))


### Dependencies

* update dependency serialize-javascript@&lt;7.0.5 to v7.0.6 ([#292](https://github.com/mbryantms/folio/issues/292)) ([a58d5ec](https://github.com/mbryantms/folio/commit/a58d5ec5209a0c5fe28ce7c0c758f26a3cda6aed))
* update radix-ui ([#293](https://github.com/mbryantms/folio/issues/293)) ([d179f48](https://github.com/mbryantms/folio/commit/d179f484a2c750ceb84686f67d8cd501982355b3))

## [0.22.5](https://github.com/mbryantms/folio/compare/v0.22.4...v0.22.5) (2026-06-21)


### Changed

* **rails:** reduce On Deck rail work ([#290](https://github.com/mbryantms/folio/issues/290)) ([8cb5fcc](https://github.com/mbryantms/folio/commit/8cb5fcc07249a772231758d3b3ef78720f1eb03b))

## [0.22.4](https://github.com/mbryantms/folio/compare/v0.22.3...v0.22.4) (2026-06-21)


### Fixed

* **ui:** flatten dropdown submenus on touch so they aren't off-screen ([#288](https://github.com/mbryantms/folio/issues/288)) ([a16cd25](https://github.com/mbryantms/folio/commit/a16cd2568f8ca0647ac2202ec443dc88d06964f0))

## [0.22.3](https://github.com/mbryantms/folio/compare/v0.22.2...v0.22.3) (2026-06-20)


### Fixed

* **ui:** keep dropdown menus + submenus inside the safe area ([#285](https://github.com/mbryantms/folio/issues/285)) ([5c13a86](https://github.com/mbryantms/folio/commit/5c13a861e5bcaabb6978561435d6f683d10163a8))
* **ui:** keep popover/select/hover-card/tooltip inside the safe area ([#286](https://github.com/mbryantms/folio/issues/286)) ([cabed53](https://github.com/mbryantms/folio/commit/cabed53a602b314d493982403c86f661db8bb79c))

## [0.22.2](https://github.com/mbryantms/folio/compare/v0.22.1...v0.22.2) (2026-06-20)


### Changed

* **rails:** batch On Deck next-up picks (O(1) round-trips) ([#283](https://github.com/mbryantms/folio/issues/283)) ([790136c](https://github.com/mbryantms/folio/commit/790136c795dbcad41dfde93f312ab43597a075cb))

## [0.22.1](https://github.com/mbryantms/folio/compare/v0.22.0...v0.22.1) (2026-06-20)


### Fixed

* **web:** reliably anchor CBL home rails on the Up Next issue ([#281](https://github.com/mbryantms/folio/issues/281)) ([96be135](https://github.com/mbryantms/folio/commit/96be135eb8b678415c1e66acbfd3787f7c5a0df8))

## [0.22.0](https://github.com/mbryantms/folio/compare/v0.21.0...v0.22.0) (2026-06-18)


### Added

* **admin:** create user with a one-time temp password (3.8 / D9) ([#280](https://github.com/mbryantms/folio/issues/280)) ([2bfa3d9](https://github.com/mbryantms/folio/commit/2bfa3d91db23d1bdd7b815cb275f5239457dc86d))
* **collections:** recently-used collections in the add-to-collection picker (3.7) ([#276](https://github.com/mbryantms/folio/issues/276)) ([3efdbb7](https://github.com/mbryantms/folio/commit/3efdbb7d257f924d775d15d6106662e5f50c2ebf))
* **collections:** undo collection deletes (B6) ([#274](https://github.com/mbryantms/folio/issues/274)) ([a824a8d](https://github.com/mbryantms/folio/commit/a824a8d516318e5aadf66de930a5978fd93e31e2))
* **discovery:** card hover previews + surprise-me on the Recently Added rail (3.7) ([#278](https://github.com/mbryantms/folio/issues/278)) ([d74a3c2](https://github.com/mbryantms/folio/commit/d74a3c2f01ae7aa5c9f65b25501d8078c5d8bece))

## [0.21.0](https://github.com/mbryantms/folio/compare/v0.20.0...v0.21.0) (2026-06-18)


### Added

* **covers:** responsive cover variants — small [@sm](https://github.com/sm) tier + srcset (G9) ([#270](https://github.com/mbryantms/folio/issues/270)) ([5a37d8f](https://github.com/mbryantms/folio/commit/5a37d8fbed7bb86e606f42c4be4c723c3e2b27bb))


### Fixed

* **a11y:** keyboard-focusable widget handle + heading hierarchy + cover announce (E8/E9) ([#271](https://github.com/mbryantms/folio/issues/271)) ([51661dc](https://github.com/mbryantms/folio/commit/51661dc33b0de8b1c816e9257831b0f933725a5d))
* **web:** purpose-shaped empty states + caught-up/search copy (3.7) ([#272](https://github.com/mbryantms/folio/issues/272)) ([cccd5d7](https://github.com/mbryantms/folio/commit/cccd5d78dadb9ceb0dc3458412ebdd9b0567c6c1))

## [0.20.0](https://github.com/mbryantms/folio/compare/v0.19.0...v0.20.0) (2026-06-17)


### Added

* **jobs:** run cover-phash + variant-cover backfills as apalis jobs (B17) ([#268](https://github.com/mbryantms/folio/issues/268)) ([1d88f57](https://github.com/mbryantms/folio/commit/1d88f5708258b80321e650674ecd19b09875be07))
* **library:** surface bulk-archive skip reasons + keep skipped selected (B17) ([#264](https://github.com/mbryantms/folio/issues/264)) ([241be22](https://github.com/mbryantms/folio/commit/241be22dd4f01a91bd8c336258b1dc873df4b715))
* **metadata:** add a "Recent applies" feed to the metadata dashboard (B14) ([#267](https://github.com/mbryantms/folio/issues/267)) ([e1e56fb](https://github.com/mbryantms/folio/commit/e1e56fbf0062bf07ffff8555d5f89a8c21f938f6))
* **metadata:** surface provider quota + retry ETA in the match dialog (B13) ([#265](https://github.com/mbryantms/folio/issues/265)) ([ba8a5f2](https://github.com/mbryantms/folio/commit/ba8a5f2e777667fb3a48d13d4422f64be568eb5f))


### Fixed

* **web:** skeleton loading states match their real page layouts ([#269](https://github.com/mbryantms/folio/issues/269)) ([dca255a](https://github.com/mbryantms/folio/commit/dca255a52485203def7f9281cb53cf2f9e871137))

## [0.19.0](https://github.com/mbryantms/folio/compare/v0.18.0...v0.19.0) (2026-06-17)


### Added

* **admin:** surface + retry + purge dead-lettered background jobs (D8b) ([#262](https://github.com/mbryantms/folio/issues/262)) ([345872c](https://github.com/mbryantms/folio/commit/345872cb622be5ac5e92c96f0a0f3c9aaa56cc2a))
* **scanner:** cooperative scan-cancel — worker drains without reconcile (D8a) ([#260](https://github.com/mbryantms/folio/issues/260)) ([1732848](https://github.com/mbryantms/folio/commit/1732848fe4ffcdd4db1f1ed51b2f178039065daa))


### Fixed

* **metadata:** don't fail sidecar rewrite when a duplicate/nested ComicInfo is dropped ([#263](https://github.com/mbryantms/folio/issues/263)) ([4e8977a](https://github.com/mbryantms/folio/commit/4e8977af75d0ff39f4ec78e9fd5eff9f50c584de))

## [0.18.0](https://github.com/mbryantms/folio/compare/v0.17.0...v0.18.0) (2026-06-17)


### Added

* **collections:** CBL export endpoint (3.3c) ([#249](https://github.com/mbryantms/folio/issues/249)) ([509d29b](https://github.com/mbryantms/folio/commit/509d29b79088c46779844e5d71a1606ea30b845c))
* **creators:** search box on the browse index (web-only follow-up) ([#256](https://github.com/mbryantms/folio/issues/256)) ([890a936](https://github.com/mbryantms/folio/commit/890a9367f96c275377a029def0d042a2dbf8d43c))
* **library:** copy-link / share affordances (3.3a) ([#246](https://github.com/mbryantms/folio/issues/246)) ([0a2b306](https://github.com/mbryantms/folio/commit/0a2b306b66bb2972a7dfb4f0bdae6bd0a3625625))
* **library:** inline single-field metadata edit on the issue Details tab (3.4/B12) ([#255](https://github.com/mbryantms/folio/issues/255)) ([85dad93](https://github.com/mbryantms/folio/commit/85dad934b043175cb02720d32c393c043ac4fb72))
* **library:** paginated creators browse index + sidebar entry (3.4/A11) ([#250](https://github.com/mbryantms/folio/issues/250)) ([2936742](https://github.com/mbryantms/folio/commit/29367425b8cacd95b0ff912b81bd1c6ae977b278))
* **reading-log:** CSV export endpoint (3.3b) ([#247](https://github.com/mbryantms/folio/issues/247)) ([d6536e1](https://github.com/mbryantms/folio/commit/d6536e16b3757c5be8ffdef8457e6bb0b46eec46))
* **search/browse:** A–Z jump rail (starts_with) on library grid + creators (3.4/B9) ([#253](https://github.com/mbryantms/folio/issues/253)) ([2b1532b](https://github.com/mbryantms/folio/commit/2b1532be12ed7be504df03fbda76fb33e5787da2))
* **search:** read-status facet on issue results (3.4) ([#252](https://github.com/mbryantms/folio/issues/252)) ([af1d80d](https://github.com/mbryantms/folio/commit/af1d80d49d207c30c6f70e3316ccb4e027ee499a))
* **search:** trigram typo-tolerance on issue search (3.4/B7) ([#254](https://github.com/mbryantms/folio/issues/254)) ([fe76957](https://github.com/mbryantms/folio/commit/fe76957c407e297882937028ce4e010560e2ad1c))


### Fixed

* **saved-views:** infinite-scroll the filter-view detail page (built-in views) ([#257](https://github.com/mbryantms/folio/issues/257)) ([32e9b57](https://github.com/mbryantms/folio/commit/32e9b57be6c49c408519ae6432938dbefc1f6a0c))


### Changed

* **web:** seed the SSR me + sidebar payloads into the query cache (G7) ([#258](https://github.com/mbryantms/folio/issues/258)) ([a1ddead](https://github.com/mbryantms/folio/commit/a1ddead42257c5ebb7a435dc1533d73e5669b73e))
* **web:** stop rebuilding infinite-scroll observers every render (G10) ([#259](https://github.com/mbryantms/folio/issues/259)) ([e0fb05b](https://github.com/mbryantms/folio/commit/e0fb05b46d8e0d449c344522db3e75bb3cf8ddba))

## [0.17.0](https://github.com/mbryantms/folio/compare/v0.16.0...v0.17.0) (2026-06-16)


### Added

* **shell:** IA renames + breadcrumbs (3.1b) ([#245](https://github.com/mbryantms/folio/issues/245)) ([c55b2ae](https://github.com/mbryantms/folio/commit/c55b2ae3080408715fad857f8f3df7b8ec5b3f31))
* **shell:** mobile bottom nav + wayfinding (3.1a) ([#243](https://github.com/mbryantms/folio/issues/243)) ([4e7f63a](https://github.com/mbryantms/folio/commit/4e7f63a34aa516143f584ac91049d5068183b1f5))

## [0.16.0](https://github.com/mbryantms/folio/compare/v0.15.0...v0.16.0) (2026-06-16)


### Added

* **library:** unified /views index for saved content (3.2 / A3) ([#239](https://github.com/mbryantms/folio/issues/239)) ([43ad3d5](https://github.com/mbryantms/folio/commit/43ad3d5fed6619008c6ac850de517a39efeadaa7))
* **search:** saved-content palette sources + admin search trigger (A4) ([#240](https://github.com/mbryantms/folio/issues/240)) ([37cdae5](https://github.com/mbryantms/folio/commit/37cdae521c07966e707166633a0f004b1fa6c8c3))

## [0.15.0](https://github.com/mbryantms/folio/compare/v0.14.0...v0.15.0) (2026-06-16)


### Added

* **cbl:** bulk-resolve similar entries + auto-advance (2.6 / B10) ([#237](https://github.com/mbryantms/folio/issues/237)) ([c3f2858](https://github.com/mbryantms/folio/commit/c3f285857ef9edd389c7a1cb626f773424170b46))
* **metadata:** "mark metadata complete" escape hatch (2.6 / B4 server) ([#230](https://github.com/mbryantms/folio/issues/230)) ([cd411c1](https://github.com/mbryantms/folio/commit/cd411c1914406656b1a457e9448f6ab2b843577d))
* **metadata:** "Needs metadata" chips deep-link to the match dialog (2.6 / B4) ([#233](https://github.com/mbryantms/folio/issues/233)) ([0738c3b](https://github.com/mbryantms/folio/commit/0738c3bffbc77ca555ee40cfa3ee61e633d11a6b))
* **metadata:** auto-advance through the needs-metadata worklist (2.6 / B4) ([#235](https://github.com/mbryantms/folio/issues/235)) ([5a3a531](https://github.com/mbryantms/folio/commit/5a3a53193175051586719b73765520f996489580))
* **metadata:** bulk fetch routes through a batch + "Review results" (2.6 / B5) ([#236](https://github.com/mbryantms/folio/issues/236)) ([675d341](https://github.com/mbryantms/folio/commit/675d3414e41debbe55500a2694cb8e109f3ec3b9))
* **metadata:** URL-addressable "Needs metadata" worklist grid (2.6 / B4) ([#234](https://github.com/mbryantms/folio/issues/234)) ([68991c3](https://github.com/mbryantms/folio/commit/68991c39679e64fd862ec4a7a37de5307df455c8))


### Fixed

* **metadata:** honor the accepted overlay in the saved-view completeness filter (2.6 / B4) ([#232](https://github.com/mbryantms/folio/issues/232)) ([45be605](https://github.com/mbryantms/folio/commit/45be6053f9430979bec55af8fb09dbbcd5666c47))


### Changed

* **web:** lazy-load the heavy series/issue dialogs (2.6 / G6) ([#229](https://github.com/mbryantms/folio/issues/229)) ([2a0aea7](https://github.com/mbryantms/folio/commit/2a0aea76fa442aebb0f2c1a94a62def8e2c3dcc5))


### Dependencies

* update lucide monorepo to v1.18.0 ([#225](https://github.com/mbryantms/folio/issues/225)) ([007b189](https://github.com/mbryantms/folio/commit/007b18908e7debbb2c1998cdc82209cd12b33efb))
* update pnpm to v11.7.0 ([#226](https://github.com/mbryantms/folio/issues/226)) ([ab65664](https://github.com/mbryantms/folio/commit/ab65664921dca42f042f7f7d1f2705b385c62d3c))

## [0.14.0](https://github.com/mbryantms/folio/compare/v0.13.1...v0.14.0) (2026-06-15)


### Added

* **admin:** cursor-paginate per-library scan runs + users total (D5/D9) ([#203](https://github.com/mbryantms/folio/issues/203)) ([e728cd3](https://github.com/mbryantms/folio/commit/e728cd363a8c18b4bd642e33efeea00539802df4))
* **admin:** finish admin-form polish — reset, thumbnail split, resync, error binding (2.8 / D7 + H2) ([#219](https://github.com/mbryantms/folio/issues/219)) ([e69ff89](https://github.com/mbryantms/folio/commit/e69ff89cc07816d27ef1c78048ba19b73393e708))
* **admin:** metadata refresh cron uses CronInput + restart hint (2.8 / D9) ([#217](https://github.com/mbryantms/folio/issues/217)) ([6ec2f3d](https://github.com/mbryantms/folio/commit/6ec2f3d26ced66d9de1b6798d65a8b0eb05a398a))
* **admin:** restart-pending banner from boot-vs-current settings (2.8 / D9) ([#218](https://github.com/mbryantms/folio/issues/218)) ([408c39d](https://github.com/mbryantms/folio/commit/408c39dea552eca607a0883df0b2635e5cab85e5))
* **admin:** server-paginated + faceted per-library health-issues (D5) ([#209](https://github.com/mbryantms/folio/issues/209)) ([472d0c8](https://github.com/mbryantms/folio/commit/472d0c8e83aa850a98f8e138a39cdeeb09c61d6c))
* **admin:** unsaved-changes guard on the long admin forms (2.8 / D6) ([#215](https://github.com/mbryantms/folio/issues/215)) ([cb6bfa8](https://github.com/mbryantms/folio/commit/cb6bfa8cbd7f3d43cdd672454d776ad3f0595957))
* **series/issue:** gear-icon actions + Read incognito ([#205](https://github.com/mbryantms/folio/issues/205)) ([087eeb2](https://github.com/mbryantms/folio/commit/087eeb21368bcbe8323177f7745775e8f4109198))


### Fixed

* **admin:** per-row pending + optimistic-hide rollback on admin lists (2.8 / D7) ([#216](https://github.com/mbryantms/folio/issues/216)) ([c94c273](https://github.com/mbryantms/folio/commit/c94c2739fb88fc773a3b20d519bbf4ee64871db2))
* **admin:** wrap audit payload + widen beacon clear target (D10) ([#204](https://github.com/mbryantms/folio/issues/204)) ([05e46d7](https://github.com/mbryantms/folio/commit/05e46d7a0c27a4304dbbb8e25588035a8306b812))


### Changed

* **test:** integration tests via cargo-nextest on a shared external Postgres (CI-speed Phase 2) ([#210](https://github.com/mbryantms/folio/issues/210)) ([fc46c81](https://github.com/mbryantms/folio/commit/fc46c815c17b3f9e8794ad8424d62fd6da9cfdca))
* **test:** share Redis across tests + oversubscribe nextest (CI-speed Phase 3) ([#222](https://github.com/mbryantms/folio/issues/222)) ([6ce7635](https://github.com/mbryantms/folio/commit/6ce763561df62aadd406ca8ca1c0e9f2d73b186a))
* **test:** shared Postgres + template-DB clone per test (CI-speed Phase 1) ([#208](https://github.com/mbryantms/folio/issues/208)) ([e82ffc6](https://github.com/mbryantms/folio/commit/e82ffc6175b36c9809bb02b67305b6ba88ce5b52))


### Dependencies

* update dependency react-hook-form to v7.79.0 ([#223](https://github.com/mbryantms/folio/issues/223)) ([6891584](https://github.com/mbryantms/folio/commit/68915840b42a94f22a8b72208a203374ed784fdf))
* update dependency sass to v1.101.0 ([#224](https://github.com/mbryantms/folio/issues/224)) ([282668f](https://github.com/mbryantms/folio/commit/282668fad2d124924d28d367c0fa2649ed3128e3))
* update rust crate time to v0.3.49 ([#220](https://github.com/mbryantms/folio/issues/220)) ([09b6a7c](https://github.com/mbryantms/folio/commit/09b6a7c9d9b561ba0198f862d76b545980466424))
* update scalar monorepo to v0.9.46 ([#143](https://github.com/mbryantms/folio/issues/143)) ([2e44031](https://github.com/mbryantms/folio/commit/2e44031231f69d87356c0ae514039aab47da0bb4))
* update tailwindcss monorepo to v4.3.1 ([#221](https://github.com/mbryantms/folio/issues/221)) ([932d9cd](https://github.com/mbryantms/folio/commit/932d9cd3d4f07f6fd24121661aad9872d4d0e544))

## [0.13.1](https://github.com/mbryantms/folio/compare/v0.13.0...v0.13.1) (2026-06-14)


### Fixed

* **admin:** hide the users pager on a single page (D9) ([#196](https://github.com/mbryantms/folio/issues/196)) ([35d29d4](https://github.com/mbryantms/folio/commit/35d29d4dde715563f60cf95da80c836c963b3ee2))
* **admin:** keyboard-accessible data-table row expander (E8) ([#195](https://github.com/mbryantms/folio/issues/195)) ([049f368](https://github.com/mbryantms/folio/commit/049f3682c6288ee13f04cb049d6706f4928842b5))
* **bookmarks:** keep search + Select + card-size on one row ([#201](https://github.com/mbryantms/folio/issues/201)) ([e71fa74](https://github.com/mbryantms/folio/commit/e71fa74f35b4a19c36d62023da68f9da827d87c5))
* **mobile:** hide the cover kebab on touch; long-press opens the sheet ([#198](https://github.com/mbryantms/folio/issues/198)) ([dbc7c2f](https://github.com/mbryantms/folio/commit/dbc7c2f5d42d31a5cf75c09010535aba8803fc6b))
* **reader:** mention swipe-to-turn in the first-run overlay (C5) ([#200](https://github.com/mbryantms/folio/issues/200)) ([cea2b7e](https://github.com/mbryantms/folio/commit/cea2b7ee3aaae3ea3ca6f1e20db7074e7640f206))
* **ui:** portal tooltips so they aren't trapped under page content ([#199](https://github.com/mbryantms/folio/issues/199)) ([7b12266](https://github.com/mbryantms/folio/commit/7b12266667c4f06b9d98ffa30cf4622df4d12610))

## [0.13.0](https://github.com/mbryantms/folio/compare/v0.12.0...v0.13.0) (2026-06-14)


### Added

* **reader:** blur-up page placeholder from strip thumbnails (C3) ([#194](https://github.com/mbryantms/folio/issues/194)) ([0b8eb02](https://github.com/mbryantms/folio/commit/0b8eb02ac80b2414e226d4a65aff54be5b7892e6))


### Fixed

* **reader:** strip NUL bytes from MarkerEditor that broke dev highlight ([#190](https://github.com/mbryantms/folio/issues/190)) ([a92eeec](https://github.com/mbryantms/folio/commit/a92eeec5368a841dafae69d274f01b41b917cda1))
* **search:** compact recent-search pills ([#191](https://github.com/mbryantms/folio/issues/191)) ([8ae05db](https://github.com/mbryantms/folio/commit/8ae05dbd8f962a5eeb849ccc2f4243eb5017cc63))


### Changed

* **reader:** lazy-load the OCR/crop path off select-text/image (G6) ([#193](https://github.com/mbryantms/folio/issues/193)) ([4d64a29](https://github.com/mbryantms/folio/commit/4d64a29e4dfa1efcca30220f85c6482657fd66b5))

## [0.12.0](https://github.com/mbryantms/folio/compare/v0.11.0...v0.12.0) (2026-06-13)


### Added

* **bookmarks:** multi-select, flat sort, and total count (B11) ([#173](https://github.com/mbryantms/folio/issues/173)) ([79c0c1c](https://github.com/mbryantms/folio/commit/79c0c1c60c1b69a9b2bc2a4d408a47c49132aa49))
* **library:** grid filter URL state + read-status filter (B1/B2) ([#168](https://github.com/mbryantms/folio/issues/168)) ([38702c2](https://github.com/mbryantms/folio/commit/38702c2f803f498cb3871706a4aa66315061a33e))
* **library:** multi-select on the library grid (B3, E9) ([#172](https://github.com/mbryantms/folio/issues/172)) ([339277e](https://github.com/mbryantms/folio/commit/339277e0bab2b728e5ce6ccc2f6ee28f1ca90ef0))
* **library:** persistent cover kebab + one-time hint on touch (B16) ([#175](https://github.com/mbryantms/folio/issues/175)) ([1da13ac](https://github.com/mbryantms/folio/commit/1da13ac2efaaa00d37a2e7e171ce8ebfa0b3835f))
* **library:** window-virtualize the grid + scroll restore (G1, B15) ([#177](https://github.com/mbryantms/folio/issues/177)) ([59e7671](https://github.com/mbryantms/folio/commit/59e76715962cbfaea9c2c82ab87034751983cb3f))
* **library:** window-virtualize the IssuesPanel main run (G1) ([#178](https://github.com/mbryantms/folio/issues/178)) ([607af59](https://github.com/mbryantms/folio/commit/607af59cf6b1453e18c283d2a579ba5bbfcf2bb3))
* **reader:** keyboard/SR-reachable region markers (E4) ([#188](https://github.com/mbryantms/folio/issues/188)) ([b887417](https://github.com/mbryantms/folio/commit/b8874172cad02e5beb9f189b83898dcf0ed27175))
* **reader:** layer Escape — collapse chrome/strip before exiting (E6) ([#187](https://github.com/mbryantms/folio/issues/187)) ([04335bb](https://github.com/mbryantms/folio/commit/04335bb0e0b56a7f313a990f8421bfd495425b9d))
* **reader:** lazy marker editor + active-mode pill (C7, bundle ratchet) ([#183](https://github.com/mbryantms/folio/issues/183)) ([068573b](https://github.com/mbryantms/folio/commit/068573b5221fc8c1d79658101f2e87bca7ba4502))
* **reader:** marker editor dirty-guard (C7) ([#184](https://github.com/mbryantms/folio/issues/184)) ([f4c1ec8](https://github.com/mbryantms/folio/commit/f4c1ec8388f3854cce6170d264c54700cf1172cb))
* **reader:** one-time first-run orientation overlay (C5) ([#185](https://github.com/mbryantms/folio/issues/185)) ([72f48e5](https://github.com/mbryantms/folio/commit/72f48e51e322f028460ee83730bf86dffe8dab65))
* **reader:** page-load error+retry, page-nav keys, hide iOS fullscreen (C3, C13, C11) ([#182](https://github.com/mbryantms/folio/issues/182)) ([c5c91db](https://github.com/mbryantms/folio/commit/c5c91db0d11d2d50fc59f7c00f7f2523d510da6d))
* **reader:** persist brightness & sepia across reloads (E4) ([#186](https://github.com/mbryantms/folio/issues/186)) ([0a6039e](https://github.com/mbryantms/folio/commit/0a6039ea068857ae513a1a0159d467dab0c27c1b))
* **reader:** transform zoom + drag-to-pan via +/-/0 keybinds (C9, part 1) ([#180](https://github.com/mbryantms/folio/issues/180)) ([d242e79](https://github.com/mbryantms/folio/commit/d242e796e7d66dc583aa2764c35a1792c5ae7b8d))
* **reader:** unify the gesture-claim layer — overflow pan + double-tap zoom (C4, C9) ([#181](https://github.com/mbryantms/folio/issues/181)) ([d365a00](https://github.com/mbryantms/folio/commit/d365a00d154b166b8b0d30d3ebeeb070e81d03c2))
* **reader:** webtoon rescue — windowing, end footer, progress integrity (C1b/C2/C12) ([#179](https://github.com/mbryantms/folio/issues/179)) ([ca5a907](https://github.com/mbryantms/folio/commit/ca5a9070fe2e66a9d8ab2f8413e78330976c94cd))
* **search:** multi-select on series + issue result grids (B3) ([#174](https://github.com/mbryantms/folio/issues/174)) ([4915653](https://github.com/mbryantms/folio/commit/49156539f412d77650a49b29ea86cf92d422d07b))
* **search:** rebuild the ⌘K modal on cmdk (E2) ([#170](https://github.com/mbryantms/folio/issues/170)) ([ac77fd6](https://github.com/mbryantms/folio/commit/ac77fd6f8c898be219c7a5a8f9fb091c968c34cd))
* **search:** retire legacy /?q= SearchView, redirect to /search (E2) ([#171](https://github.com/mbryantms/folio/issues/171)) ([017a662](https://github.com/mbryantms/folio/commit/017a662ac94f8413626e9e33dd4c0b799bdd0978))
* **server:** error-envelope field-level validation details ([#163](https://github.com/mbryantms/folio/issues/163)) ([a5d838c](https://github.com/mbryantms/folio/commit/a5d838c2e51b68d246696706d1961466ba9c4abd))
* **server:** health-issue un-dismiss endpoint ([#161](https://github.com/mbryantms/folio/issues/161)) ([843b200](https://github.com/mbryantms/folio/commit/843b20002835fba6ac0fcdd03fc5b67481df6491))
* **server:** issue_id filter on GET /progress ([#159](https://github.com/mbryantms/folio/issues/159)) ([b118dfe](https://github.com/mbryantms/folio/commit/b118dfee4f51b4ef84a51ccf7518b93f400d347f))
* **server:** markers bulk-delete endpoint ([#160](https://github.com/mbryantms/folio/issues/160)) ([f3d852f](https://github.com/mbryantms/folio/commit/f3d852f9a9a5cb09200558b5c38571fd61898f60))
* **ui:** semantic status tokens + sweep (F1/F2) ([#167](https://github.com/mbryantms/folio/issues/167)) ([08da1ee](https://github.com/mbryantms/folio/commit/08da1ee0620c75f305e2fd1fe0545d591b09222f))
* **web:** enable React Compiler ([#162](https://github.com/mbryantms/folio/issues/162)) ([3d7af8a](https://github.com/mbryantms/folio/commit/3d7af8a9749f69816fae31ed3db82ee872b2b2f6))


### Fixed

* **admin:** health filters, settings reset, cancelled scans, stale copy ([#153](https://github.com/mbryantms/folio/issues/153)) ([066f87e](https://github.com/mbryantms/folio/commit/066f87e42968f7a0d780335cf7e37b22fa27f949))
* **deps:** bump esbuild to 0.28.1 (GHSA-gv7w-rqvm-qjhr) ([#164](https://github.com/mbryantms/folio/issues/164)) ([942bf47](https://github.com/mbryantms/folio/commit/942bf47d94f223b456e4fcd3f628855afbb9cd71))
* **reader:** keyboard tab order, progress integrity, error boundary ([#154](https://github.com/mbryantms/folio/issues/154)) ([1953a8d](https://github.com/mbryantms/folio/commit/1953a8d2bdf78ccd59e43a49e278282d689fef50))
* **server:** nonce next-themes bootstrap instead of CSP hash allowlist ([#158](https://github.com/mbryantms/folio/issues/158)) ([a2325f4](https://github.com/mbryantms/folio/commit/a2325f49ca781938b6a4f8808f59b7c78a83b79d))
* **ui:** Select toggles to Cancel; theme the bookmarks toggles ([#176](https://github.com/mbryantms/folio/issues/176)) ([e376c3f](https://github.com/mbryantms/folio/commit/e376c3f51951bd83176bdce01f9e1ac6b37520c6))
* **web:** a11y + first-run quick wins, dead code ([#157](https://github.com/mbryantms/folio/issues/157)) ([d036714](https://github.com/mbryantms/folio/commit/d0367145f5b421a07c58be404c4a161bc374e087))
* **web:** query retry policy, SSR waterfalls, grid render hygiene ([#155](https://github.com/mbryantms/folio/issues/155)) ([58d55d1](https://github.com/mbryantms/folio/commit/58d55d1584a0b5e66dde43009eba3333d2095b78))

## [0.11.0](https://github.com/mbryantms/folio/compare/v0.10.5...v0.11.0) (2026-06-12)


### Added

* **ocr:** recognition quality pipeline + bubble-aware tap-to-OCR ([#149](https://github.com/mbryantms/folio/issues/149)) ([39201e9](https://github.com/mbryantms/folio/commit/39201e99f1a431d04f6578a90dcb6dc7f2a0c511))
* **reader:** add next-issue detail link to the end-of-issue card ([#150](https://github.com/mbryantms/folio/issues/150)) ([3a1f607](https://github.com/mbryantms/folio/commit/3a1f6078ce304de3a667ec904de916d6a2a22c98))

## [0.10.5](https://github.com/mbryantms/folio/compare/v0.10.4...v0.10.5) (2026-06-12)


### Fixed

* **deps:** update nextjs monorepo to v16.2.9 ([#144](https://github.com/mbryantms/folio/issues/144)) ([1ac14f1](https://github.com/mbryantms/folio/commit/1ac14f1aebf8ebb544e0bd5b8e99bfaaa5a87e98))

## [0.10.4](https://github.com/mbryantms/folio/compare/v0.10.3...v0.10.4) (2026-06-11)


### Fixed

* **rails:** gate On Deck CBL cards on saved-view wrapper + frontier activity ([#137](https://github.com/mbryantms/folio/issues/137)) ([b79c415](https://github.com/mbryantms/folio/commit/b79c4156d403e30553c98948d94179c4806aee51))

## [0.10.3](https://github.com/mbryantms/folio/compare/v0.10.2...v0.10.3) (2026-06-11)

> [!IMPORTANT]
> **Action required if you run Folio behind a reverse proxy.** As of this
> release, `X-Forwarded-For` is honored **only** from hops listed in the new
> `COMIC_TRUSTED_PROXIES` setting (a comma-separated list of CIDRs or bare IPs).
> The default is empty, so until you set it Folio uses the **connecting peer's**
> IP — meaning every request behind nginx / Caddy / Traefik will be attributed
> to the proxy's address. Set `COMIC_TRUSTED_PROXIES` to your proxy's IP/CIDR to
> restore real client IPs for rate-limiting buckets and audit-log entries. Direct
> (non-proxied) deployments need no change. This closes a spoofing vector where a
> client could forge `X-Forwarded-For` to evade per-IP rate limits or poison
> audit IPs (#131).


### Fixed

* **deps:** update dependency react-hook-form to v7.78.0 ([#123](https://github.com/mbryantms/folio/issues/123)) ([5851c3e](https://github.com/mbryantms/folio/commit/5851c3e79821b383608a12f84e4d1635f952957e))
* **jobs:** chunk scan-event writes, self-heal scan-coalescing keys, and surface dead-lettered jobs ([#133](https://github.com/mbryantms/folio/issues/133)) ([59e1ee4](https://github.com/mbryantms/folio/commit/59e1ee4b3582b17f2ceeaa0b4dd73c3eb5d8f917))
* **jobs:** stop scan_series retry churn on recorded failures (OPS-3 tail) ([#135](https://github.com/mbryantms/folio/issues/135)) ([6e49eaf](https://github.com/mbryantms/folio/commit/6e49eaf013c8b81b6273267845a1cc1e7e1439cd))
* **security:** trust X-Forwarded-For only from configured proxies, bound image decode, harden SSRF + archive-write paths ([#131](https://github.com/mbryantms/folio/issues/131)) ([1ab7b70](https://github.com/mbryantms/folio/commit/1ab7b709325c87837507a09dee36d8470adb9ff8))


### Changed

* cache app-password auth, stream page bytes, and honor conditional (304) requests ([#132](https://github.com/mbryantms/folio/issues/132)) ([0f4e772](https://github.com/mbryantms/folio/commit/0f4e772192ceea48c096f8fa72336dca72c02594))
* serve uncompressed pages lock-free and trim read-path overhead ([#136](https://github.com/mbryantms/folio/issues/136)) ([b2166e0](https://github.com/mbryantms/folio/commit/b2166e08bcc8f2d1baecb3021a1f1bba1f3784be))

## [0.10.2](https://github.com/mbryantms/folio/compare/v0.10.1...v0.10.2) (2026-06-09)


### Fixed

* dedup On Deck cards by issue id ([#129](https://github.com/mbryantms/folio/issues/129)) ([d9d8f23](https://github.com/mbryantms/folio/commit/d9d8f2329446f88589a2286938aae73ad9dbe826))

## [0.10.1](https://github.com/mbryantms/folio/compare/v0.10.0...v0.10.1) (2026-06-08)


### Fixed

* **security:** harden auth and unsafe IO ([#114](https://github.com/mbryantms/folio/issues/114)) ([f71ff93](https://github.com/mbryantms/folio/commit/f71ff93f540487f7d2599cbb1d84749009f32d2f))

## [0.10.0](https://github.com/mbryantms/folio/compare/v0.9.5...v0.10.0) (2026-06-08)


### Added

* **auth:** opt-in OIDC auto-link to local accounts by verified email ([#120](https://github.com/mbryantms/folio/issues/120)) ([db90d31](https://github.com/mbryantms/folio/commit/db90d31ad0b8795541cd63d24b8a484ea2f25fa4))


### Fixed

* **deps:** update radix-ui ([#118](https://github.com/mbryantms/folio/issues/118)) ([ea36555](https://github.com/mbryantms/folio/commit/ea36555d6b0a8dc2cd2c209d7fb7753ebd2145a6))
* **deps:** update tanstack to v5.101.0 ([#124](https://github.com/mbryantms/folio/issues/124)) ([a8a2d15](https://github.com/mbryantms/folio/commit/a8a2d1594bc39e2424e14a4145882010da178c49))

## [Unreleased]

### Fixed

- **Security hardening for auth, imports, and operational endpoints.** Password
  reset links are now single-use, first-admin bootstrap is serialized under
  concurrent signups, auth cookies use `__Host-` names with signed OIDC state,
  unsafe secret-file permissions are refused at startup, provider/CBL fetches
  reject internal-network URLs and oversized bodies, and production metrics
  require a bearer token unless explicitly opened.

### Internal

- Release workflow: a new `prepare release` dispatcher can stamp the
  changelog, open and auto-merge the changelog PR, create the release tag, and
  hand off to the image-publishing workflow without the local/manual release
  ritual.
- Docs dependency audit: Docusaurus transitive `uuid` callers are pinned to a
  patched `uuid` release.

## [0.9.5] - 2026-06-07

### Fixed

- **Duplicate provider IDs no longer wedge a scan.** When two files for one
  issue carried the same ComicVine/Metron/GTIN id, the second file&rsquo;s scan
  used to abort on a unique-constraint violation and then retry forever. The
  scanner now skips the already-claimed id and raises a **Duplicate external
  ID** finding under Admin&nbsp;→ Findings instead, so the scan completes. The
  surviving file automatically reclaims the id once a duplicate is removed (no
  more manual database cleanup), and manually adding an id that&rsquo;s already
  assigned now returns a clear conflict error.

## [0.9.4] - 2026-06-06

### Added

- **Bulk-fetch only missing or partial metadata.** A series&rsquo; bulk
  metadata fetch can now be scoped to just the issues whose metadata is
  incomplete (partial or missing) rather than every issue — saving provider
  budget and keeping the Review queue focused. The Series&nbsp;… menu&rsquo;s
  three metadata actions are grouped into one **Fetch metadata** submenu (Match
  this series · All issues · Only missing or partial).

## [0.9.3] - 2026-06-06

### Fixed

- Issue page: the "More in series" strip now stays on one horizontal rail on
  mobile instead of wrapping the previous and up-next cards.

## [0.9.2] - 2026-06-06

### Added

- **Bulk "Fill missing" / "Replace all" in the Review queue.** The metadata
  batch Review tab's _Needs review_ section gains one-click bulk actions that
  auto-apply the most-complete metadata merged across every provider that
  matched (covers prefer ComicVine), with an All / Selected scope — clearing
  the review queue without opening each item one at a time. Your pinned fields
  are preserved.

### Changed

- **Issue and series detail pages are easier to scan.** Details tabs now use
  card-based summary sections, avoid reserving empty space from large tabs, hide
  redundant provider web links, and keep empty series genre/tag fields out of
  the page header.

### Fixed

- Metadata matching: zero-padded issue numbers (e.g. `014`) now match a
  provider's unpadded number, and series search no longer hard-filters on a
  too-strict start year — fixing spurious "no matches" on issues that clearly
  exist at the provider.

### Internal

- CI/release: docs-only PRs skip redundant build work, and the release-tagging
  workflow trims steps that re-ran needlessly.

## [0.9.1] - 2026-06-06

### Added

- **Previous-issue cover on the issue page.** The in-series rail now shows the
  preceding issue's cover to the left of the next-issue strip (omitted on the
  first issue of a series); the section is retitled "More in series."
- **Clear detected (OCR) text on a marker.** The marker editor gains a "Clear"
  control to drop a highlighted region's OCR'd text.

### Changed

- **Issue & series tabs reorganized.** Both pages now lead with the same tab
  order (Credits · Cast & Setting · Details · …), and the standalone
  "Genres & Tags" tab folds into Details. Tab contents are regrouped into
  scannable categories that use the full width — full-width credit/cast rows,
  the Details fields split into Publication / Format / Library sections, and
  the issue Metadata tab's status moved into a card row.

### Fixed

- Activity tab: the ranking-dimension selector no longer overflows off the
  screen on mobile (it scrolls within the control instead).
- Home rails: an in-progress issue shown in **Continue Reading** no longer also
  appears in **On Deck**.

### Internal

- Clearing a marker's `selection` / `body` / `region` / `color` by sending
  `null` now works (a `double_option` deserialize fix; previously a silent
  no-op).
- New `GET /series/{slug}/issues/{slug}/prev` endpoint backing the
  previous-issue cover.
- Tooling/CI: a pre-commit `cargo fmt` guard (`.githooks` + `just bootstrap`);
  CI runs on `merge_group`; Renovate uses GitHub-native auto-merge
  (`platformAutomerge`); the release ritual is adapted to a protected `main`
  (changelog lands via PR, only the tag is pushed). Plus a developer-workflow
  cheat sheet under `docs/dev/`.

## [0.9.0] - 2026-06-05

### Added

- **Bulk-metadata Review queue.** A bulk fetch ("fetch all issues in a
  series", a saved view, a library refresh) now groups its per-issue/series
  runs into a single batch with live aggregate progress and one consolidated
  accept surface in `/admin/metadata` → **Review**: one-click "Accept all
  strong", per-item review that reuses the candidates already pulled by the
  batch (no re-search), and a fresh search only on no-match.
- **Metadata completeness.** Issues and series are scored against a
  provider-complete baseline (matched + cover date + summary + page count +
  a credit + cover; title/characters/arcs/genres surfaced as gaps but
  non-gating). The tier drives a card/list badge, a new series **Collection**
  tab (ownership gaps + per-issue completeness coloring), and a saved-view
  filter so you can build a "needs metadata" view.
- **Issue Metadata tab.** A per-issue overview of provenance (field → source
  → when), which sidecar files Folio has (ComicInfo / MetronInfo /
  series.json), and freshness (last synced / last rewritten).
- **Auto-resume for quota-parked fetches.** Runs parked at `awaiting_quota`
  when every provider is out of budget now resume on their own once the
  window passes, reusing the stored entity + batch so a large bulk fetch
  finishes without a re-trigger.

### Fixed

- Sign-in: auth tabs stay full-width on tablet/desktop.

### Internal

- New migrations: `metadata_batch` + `metadata_run.batch_id`; sidecar-presence
  columns (`issues.metroninfo_present`, `series.series_json_present`, both
  nullable so `NULL` reads as "unknown until next rescan", distinct from a
  definite absent).

## [0.8.1] - 2026-06-04

### Added

- **Observability: two non-overlapping admin streams.** The old unified
  `/admin/activity` feed is split into a **Server stream** (app-runtime logs +
  audit + user activity) and a **Library stream** (a durable, itemized record
  of scans, thumbnails, covers, metadata, and archive rewrites).
  - **Library activity** (`/admin/findings`): a durable `library_events`
    manifest of every change — issue/series add·update·remove·restore,
    thumbnail / metadata / archive ops — with expandable rows showing target,
    error, series, and on-disk path, alongside the health-issue and scan-run
    tabs.
  - **Scan dashboard** (`/admin/scan-dashboard`): live aggregate progress
    across a "Scan all" run — per-library status, overall completion, and a
    post-run summary of what changed — backed by a new `scan_batch` grouping.
  - **Server log** (`/admin/logs`): a Server/Library stream toggle and an
    error-code facet (every API error is captured with its `error_code`).
  - New read endpoints: `GET /admin/scan-batches[/{id}]` and
    `GET /admin/library-events`. See `docs/dev/observability.md`.

### Changed

- `/admin/activity` ("Server activity") is now audit + reading volume only;
  scan and health moved to the Library stream so the two never overlap. Nav:
  "Logs" → "Server log", "Activity" → "Server activity", plus new "Scan
  dashboard" and "Library activity" entries.

### Internal

- New migrations `library_events` + `scan_batch`; a daily retention prune
  bounds the event manifest (90 days / 50k rows per library).

## [0.8.0] - 2026-06-04

### Added

- **Phase 1 UX + architecture improvements** (#90). System theme option with
  SSR-safe hydration; backend bulk-selection operations ("all matching") plus
  an explicit "Select loaded" action; search category totals + cursor
  pagination with page-region thumbnails on marker/bookmark result cards;
  admin findings / health-issues / scan-runs tables moved to infinite-query
  pagination; `/me/account` now surfaces `email_editable` / `password_editable`
  so it only offers edits the active auth mode supports. See
  `docs/dev/ux-architecture-improvement-plan.md`.

### Changed

- **Dependency catch-up (round 3 + round 4).** Rust toolchain 1.91.1 → 1.96.0
  (+ constant_time_eq 0.5); postgres/redis completion, imageproc 0.27,
  axum-extra 0.12; web in-range bumps (next / react / react-dom 16.2.7 /
  19.2.7), openapi-typescript 7.4 → 7.13, blake3 1.8.5.
- **pnpm 10.33.2 → 11.5.1.** Security `overrides` moved to `pnpm-workspace.yaml`
  (pnpm 11 no longer reads the `pnpm` field in package.json); skipped native
  build scripts recorded via `allowBuilds`. pnpm 11 also enforces a default
  24h `minimumReleaseAge` supply-chain gate.
- **Lock-file maintenance** (#82): `@playwright/test` 1.59.1 → 1.60.0 plus
  transitive/dev-tooling refreshes (docs-site `@swc/core`,
  `@algolia/client-search`, webpack, react 19.2.7 propagation).

### Fixed

- **CI OpenAPI-drift job** had failed on every branch since the workflow
  regressed: it exec'd `openapi-typescript` from the repo root (where the dep
  doesn't exist) under suppressed stderr, and the downstream `oasdiff` step
  invoked `./oasdiff` instead of the on-PATH binary. Both fixed (#89).
- Offline toast no longer claims changes will be queued; transient failures
  keep an explicit retry path (#90).
- Series "Read from beginning" routes via the slug-based reader URL helper
  instead of the stale `/read/{issueId}` path (#90).

### Internal

- Branch-protection required checks updated to the Docker matrix job names so
  PRs are mergeable without an admin override.

## [0.7.23] - 2026-06-02

### Changed

- **Dependency catch-up (round 2).** Major/migration bumps across the stack:
  postgres 17 → 18 and redis 7 → 8 (dev + test containers), apalis 0.6 → 0.7
  (+ redis crate 0.27 → 0.32), fast_image_resize 5 → 6, and out-of-range rust
  0.x crates (imageproc 0.26, testcontainers 0.27, metrics-exporter-prometheus
  0.18, tokio-cron-scheduler 0.15). CI runner actions bumped to current majors
  (checkout v6, setup-node v6, docker/\* v7/v6/v4, cosign v4) and the
  `docker/dockerfile` syntax + dev `dex` image tags refreshed.

  **Operator note:** an existing dev `.dev-data/postgres` directory is
  PG17-initialized and will not start under PG18 — run `just dev-services-reset`
  (wipes the local dev DB) when adopting. Fresh installs and CI are unaffected.

### Removed

- Dropped the unused `notify` + `notify-debouncer-full` dependencies (declared
  but referenced nowhere).

### Internal

- Renovate tuned: `rangeStrategy` → `update-lockfile` (stops cosmetic
  manifest-floor churn), coordinated groups for cross-pinned crate sets, and
  `yaml` pinned to 1.x (override-only security pin for the docs toolchain).

## [0.7.22] - 2026-06-02

### Changed

- **Dependency refresh.** In-range lockfile updates across both stacks —
  Rust (`cargo update`, 36 crates incl. hyper 1.10, serde_json 1.0.150,
  opentelemetry_sdk 0.32.1) and web (`pnpm update`) — plus behind-by-minors
  bumps for `garde` (0.23), `lru` (0.18), and `infer` (0.19). No runtime
  behavior changes; all gates green.
- **Renovate coordinated groups.** `renovate.json` now groups the
  cross-pinned crate sets that previously surfaced as conflicting standalone
  bumps: `sea-orm + sqlx`, `apalis + redis`, and the RustCrypto
  digest/rand ecosystem (`sha2`/`hmac`/`rand`/`argon2`/`rsa`/…).

## [0.7.21] - 2026-06-02

### Fixed

- **Dead clicks after a dialog or menu closes.** Radix overlays set
  `pointer-events: none` on `<body>` while open; if the close raced a
  navigation, the lock could stick and silently kill every click on the
  page ("no actions taken"). The reset now runs on every route change
  (forward and back) instead of only when the shell first mounts, so any
  navigation un-sticks it.
- **Stalled page transitions now recover on their own.** A new loading
  watchdog mounts inside the library `loading.tsx`: if a route's content
  stays pending past ~15s (a proxy/upstream or RSC-stream stall the App
  Router can't otherwise escape), it hard-reloads the destination URL,
  with a per-URL guard so it never loops. No more spinning on the loading
  skeleton until a manual force-quit.

## [0.7.20] - 2026-06-01

### Fixed

- **iOS Safari / installed-PWA navigation hang.** The first client-side
  navigation after a fresh page load (e.g. tapping a creator pill) could
  hang on the loading skeleton, after which every link went dead until a
  reload. Root cause: the service worker's `clientsClaim` seized a page
  that had loaded _without_ the worker, and on WebKit the first RSC
  navigation through that mid-session-claimed worker never resolved. The
  worker no longer claims already-open pages, disables navigation preload,
  and hands **all** navigation/RSC requests straight to the browser — so it
  can never stall a route transition. (Supersedes the per-route allowlist
  from v0.7.19. As before, fully close/reopen the PWA — or reload the tab —
  once after upgrading to pick up the new worker.)
- **Pills now land at the top of the destination page.** Tapping a credit
  chip (→ creator page) or a cast/setting chip (→ filtered library grid)
  from a scrolled-down page could open the new page scrolled down with its
  header clipped off the top. Forward navigations within the library now
  reliably scroll to the top; back/forward still restore the previous
  scroll position.

## [0.7.19] - 2026-06-01

### Added

- **"Back to this issue" on the end-of-issue card.** The reader's up-next
  card now offers a direct link back to the current issue's detail page
  alongside the "Read" button, so you can leave to the issue you just
  finished without first advancing to the next one.

### Fixed

- **The installed PWA can now open creator pages (and other detail
  pages).** Tapping a writer/penciller credit links to `/creators/<slug>`,
  but that route — along with `/read/`, `/settings/`, `/bookmarks`, and
  `/pages/` — was missing from the service worker's native-loader bypass
  list. In the installed app the client-side navigation fell through to the
  worker's cache and hung; in a normal browser tab it worked. All
  client-navigable detail routes are now handed straight to the browser
  loader like `/series/` already was. (Takes effect once the updated
  service worker activates — fully close and reopen the PWA after upgrade.)
- **Full-width reader pages now start at the top after every page turn.**
  Tapping or swiping to a page whose image hadn't been prefetched could
  leave the viewport parked partway down the new page; scroll anchoring is
  now disabled on the reader and the top position is re-asserted once the
  page decodes.
- **Webtoon page jumps no longer flicker through intermediate pages.** A
  programmatic jump (page strip, keyboard, resume) is no longer dragged to a
  page it scrolled past mid-animation.

### Changed

- **Above-the-fold rail covers load eagerly (LCP).** The first row of cover
  images on the home rails is fetched with high priority instead of lazily,
  improving the largest-contentful-paint on the landing surface.

## [0.7.18] - 2026-06-01

### Added

- **Expanded Prometheus metrics at `/metrics`.** Added the service-level signals
  that were missing: HTTP request rate/latency/errors (`folio_http_requests_total`,
  `folio_http_request_duration_seconds`), process/runtime gauges
  (`folio_process_*` — CPU, RSS, file descriptors, threads), per-job outcomes +
  duration (`folio_jobs_processed_total`, `folio_job_duration_seconds`), and
  job-queue backlog (`folio_jobs_queue_depth`). The endpoint is unauthenticated
  by default; set the new **`COMIC_METRICS_TOKEN`** to require an
  `Authorization: Bearer` header on scrapes. Full catalogue + scrape config in
  [docs/dev/metrics.md](docs/dev/metrics.md).
- **Automated dependency monitoring.** Renovate (`renovate.json`) opens grouped
  update PRs and auto-merges safe patch/minor after CI; the weekly security
  workflow gains an OSV-Scanner sweep over both lockfiles.

### Changed

- **Node runtime upgraded 22 → 24 (Active LTS).** The web build + runtime images
  move to `node:24` / `distroless/nodejs24-debian12`; `@types/node` tracks 24.
- **The server now reports its real version and name.** The startup log
  (`Folio starting`), `/healthz`, `/readyz`, `/admin/server`, and every outbound
  HTTP `User-Agent` now show the build tag (e.g. `v0.7.18`) instead of the
  `0.0.0` / `comic-reader` placeholders.
- **Frontend dependency refresh.** All npm advisories resolved; TanStack Query
  5.100, react-hook-form 7.77 + resolvers 5.4, plus a sweep of safe Radix/UI
  bumps.
- **⚠️ Prometheus metric names renamed `comic_*` → `folio_*`** (every metric).
  **Update any Grafana dashboards or alert rules** that reference the old names.
- **JWT audience renamed `comic-reader` → `folio`.** Verification still accepts
  the legacy audience during the transition window, so existing sessions are
  **not** forced to re-authenticate on upgrade.

### Removed

- The dead, never-wired `openapi-fetch` client and the inert
  `COMIC_OTLP_ENDPOINT` env var (OTLP export was considered and dropped for v1;
  see incompleteness-audit §D-9).

### Fixed

- **The UI no longer locks up after saving an archive edit.** Removing a page
  (or any page-editor save) closed the confirm dialog and the editor in the same
  tick as the background `router.refresh()`. Radix sets `pointer-events: none` on
  `<body>` while a dialog is open and restores it on close; closing two nested
  dialogs while a soft RSC refresh ran raced that restore, and since the refresh
  doesn't remount the app shell (whose mount effect clears the lock), the whole
  page stayed unclickable until a hard refresh. The save now defers the refresh
  past the dialog close and clears any residual body lock itself.

### Security

- Resolved all outstanding npm advisories: a build-time PostCSS XSS in the web
  app, plus three High + several moderate transitive advisories in the docs-site
  build tooling (lodash, serialize-javascript, js-yaml, yaml) via root
  `pnpm.overrides`. One dev-server-only, non-exploitable advisory (sockjs → uuid)
  is documented as an accepted exception in `SECURITY-EXCEPTIONS.md`. None of
  these were reachable in the shipped server or web runtime.

## [0.7.17] - 2026-05-30

### Changed

- **"Generate page thumbnails" now queues only the issues that actually need
  them.** It previously enqueued one strip job per _active_ issue regardless of
  whether the page thumbnails already existed — so on a near-complete library it
  flooded the queue with tens of thousands of redundant jobs (the worker skipped
  each one after a disk check, but the queue depth was meaningless and took
  hours to drain). The enqueue path now does that same disk check up front and
  pushes jobs only for issues whose strips are missing or incomplete; issues
  with an unknown page count still enqueue so the worker can reconcile from the
  archive. The log line reports how many already-complete issues were skipped.

## [0.7.16] - 2026-05-30

### Added

- **The scanner now ingests CBR comics.** Previously a `.cbr` was recognized
  but skipped with an `UnsupportedArchiveFormat` health issue. A new per-library
  setting, **Convert CBR to CBZ on scan** (under Archive writeback, requires the
  master writeback toggle), makes the scanner convert each `.cbr` into a sibling
  `.cbz` in place and ingest it. Real RAR archives are decompressed and repacked
  (the original is kept as `.cbr.bak`); the conversion reuses the same audited,
  atomic archive-rewrite machinery as the page editor.
- The converter **sniffs the real container by magic bytes** rather than
  trusting the extension — a large share of `.cbr` files in the wild are
  actually ZIPs that were renamed. Those are moved into place byte-for-byte
  (an instant rename, no decompression); only genuine RAR archives take the
  decompress-and-repack path. A file that is neither is left skipped with the
  health issue.

## [0.7.15] - 2026-05-30

### Fixed

- **Navigations no longer spin forever.** The server-side API fetches that RSC
  pages depend on had no timeout, so a single hung or slow backend request
  stalled the whole render — leaving client navigations (notably exiting the
  reader and applying an archive edit, both of which land on the issue page)
  stuck on a loader until a force-quit. Server fetches now time out at 10s and
  fail into the route's error boundary, and a client-side watchdog hard-reloads
  a route whose loading state outlives ~15s — covering proxy/stream stalls the
  fetch timeout can't catch. This is the deeper layer beneath the v0.7.10
  service-worker fix.
- **The archive editor no longer shows a phantom trailing page.** It built its
  tiles from the database's `issue.page_count`, which can drift from the actual
  archive (a stale scan, or a ComicInfo `<PageCount>`), producing a blank extra
  page whose deletion errored with "ordinal out of range." The editor now reads
  the archive's real page count live (new `GET /issues/{id}/archive/page-count`)
  and builds from that, so it always matches the file.

## [0.7.14] - 2026-05-29

### Fixed

- **Home no longer inherits the previous view's scroll position.** Home, the
  library grid (`?library=…`), and search (`?q=…`) all share the `/` route, and
  the App Router only resets scroll on a pathname change — so opening Home from
  the grid or search (same path, scrolled down) left it scrolled mid-page. Home
  now resets to the top when it loads from those views. Filtering within the
  grid still preserves scroll, and other pages are unaffected.

## [0.7.13] - 2026-05-29

### Changed

- **Reverted the compact single-row mobile list headers** (Bookmarks, All
  Libraries, CBL list) introduced in v0.7.7. Those headers now stack their
  control rows again as they did before, on mobile and desktop. This also
  removes the `PageHeader` `descriptionClassName` prop and the Libraries
  toolbar's `⋯` overflow that folded Save-as-view / Clear-filters.

## [0.7.12] - 2026-05-29

### Added

- **Bulk archive editing.** The multi-select toolbar on the series, collection,
  and reading-list views gains an admin-only **Edit archives…** action that
  applies one operation across the whole selection — rotate cover, rotate every
  page, or remove the first/last N pages. Each op is _relative_, lowered per
  issue once its page count is known (so "remove the last page" does the right
  thing on every archive, and removal never empties a file). The server skips
  issues whose library has writeback disabled or whose format isn't editable and
  reports them back, so nothing is silently dropped.
- **Admin Queue page** (`/admin/queue`): a live pending-job depth overview
  across all queues (now including archive edits) plus an **Archive operations**
  tab listing recent edits from the audit trail with per-row drill-down.
- **Archive backups storage card** on the library health page — total size,
  file count, and oldest/newest of the `.bak` safety backups the editor keeps,
  so operators can gauge disk use.

### Fixed

- **Highlight thumbnails no longer squish on non-2:3 pages.** A saved highlight
  on a double-page spread (or any page that isn't ~2:3) rendered horizontally
  compressed in the markers grid, because the tile assumed every page is 2:3.
  New markers now stamp the page's natural dimensions at capture time and the
  grid renders them at their true aspect — with no layout reflow. (Markers saved
  before this update keep the old approximation until re-created.)

### Changed

- **Covers now open in an in-app lightbox instead of a new browser tab.** A
  cover tile in the issue's Covers tab was a `target="_blank"` link to the
  raw image bytes — fine in a browser, but an installed PWA has no new tab to
  open, so it navigated the app itself onto the chromeless image endpoint with
  no way back. Tiles now open a full-resolution viewer inside the app: page
  between covers (arrows or ←/→), tap the backdrop or press Esc to close back
  to the gallery. Controls are inset from the device safe areas so they clear
  the iOS status bar and home indicator.

## [0.7.10] - 2026-05-29

### Fixed

- **Exiting the reader no longer hangs on a spinner.** The exit arrow does a
  client-side navigation to the issue page; that request shares a path prefix
  (`/series/…`) with the API hard-guard in the service worker, which re-fetched
  it via `respondWith(fetch(request))` — forwarding the request's abort signal.
  When the App Router superseded the in-flight RSC fetch (intermittently, under
  the reader's decode load), the forwarded signal aborted the worker's fetch and
  the router stranded on the route's loading state until a hard reload. The
  worker now hands these requests to the browser's native loader (matching the
  cross-origin branch), signal intact — no re-fetch, no stranded navigation.
  Existing PWA clients pick up the fix once the new service worker activates
  (close all tabs, or accept the update prompt).
- **iOS PWA: the status bar no longer overlaps the comic art.** With the
  translucent status bar the reader painted full-screen, so the clock / battery /
  home indicator sat on top of the page. The reader now insets its image by the
  device safe areas, so the status bar and home indicator land on the black
  letterbox instead of the art. (iOS can't hide the status bar from a PWA; this
  keeps it clear of the page. No-op off-iOS, where the insets are zero.)

## [0.7.9] - 2026-05-29

### Fixed

- **Covers no longer flash white and paint in top-to-bottom as a page loads.**
  Library/series/issue pages render covers client-side, and the `Cover`
  component had no placeholder or fade — each cover painted onto the page as
  it loaded, cascading down the grid. Covers now sit on a stable dark tile
  and fade in once decoded (cached covers paint instantly, no fade), matching
  the reader's page-image behavior.
- **Library grid loading skeleton** is now a neutral cover-card grid instead
  of a rails shape, so it no longer mismatches the `?library=` grid view
  while loading.

## [0.7.8] - 2026-05-29

### Changed

- **Seamless reader page turning.** Page prefetch now decodes and retains the
  upcoming/previous pages (`img.decode()` + retained element) instead of only
  warming the byte cache, so the next/prev `<img>` mounts already-decoded and
  the flip is instant — no re-decode, no entrance fade. Prefetch now covers
  both directions (3 ahead / 2 behind), dedupes, caps concurrency, and works
  in webtoon mode; the visible page loads at `fetchPriority="high"`.
- **Smoother page map.** Strip thumbnails are pre-warmed around the current
  page when the reader opens (filling the cache and kicking server-side
  generation early) and load eagerly within the visible window, so the strip
  no longer flashes blank placeholders as it slides up.
- **Snappier page transitions.** Slide trimmed 280→210ms, fade 220→160ms.

## [0.7.7] - 2026-05-29

### Changed

- **More compact list headers on mobile.** The Bookmarks, All Libraries, and
  CBL-list headers stacked many full-width control rows, pushing content far
  down on phones. Now: search grows to fill one row with the density/view
  toggle (Bookmarks) or trailing controls (Libraries) beside it; the Libraries
  toolbar's secondary actions (Save as view, Clear filters) fold into a `⋯`
  overflow; the Bookmarks reference blurb is hidden on small screens; and the
  CBL search grows on mobile. (CBL's stats-pills/controls restructure is a
  follow-up.)

## [0.7.6] - 2026-05-29

### Fixed

- **Metadata apply now refreshes open tabs without a page reload.** Applying
  is async; the match dialog only re-hydrated on the writeback path (waiting
  for the rescan's `scan.completed`). A DB-direct (non-writeback) apply had no
  completion signal, so an already-open **Covers** or **Notes** tab stayed
  stale until a manual refresh. The apply job now broadcasts a
  `metadata.applied` event the dialog waits on, so both paths re-hydrate.
- **Action-menu "Thumbnails" item no longer highlights differently** from its
  siblings. The dropdown sub-trigger now flips text to `accent-foreground`
  (and animates) on hover/focus/open like a regular menu item, instead of
  showing the accent background with default-colour text.
- **Dropdown menus now scroll instead of overflowing the screen.** A long
  action menu opened mid-page on mobile ran items off-screen (up or down)
  with no way to reach them. Menu (and submenu) content is now capped to the
  available viewport height and scrolls.

## [0.7.5] - 2026-05-29

### Fixed

- **`GET /libraries/{id}` 404'd when called with a UUID.** The endpoint
  resolved only by slug, but the fetch-metadata dialog holds the issue's
  `library_id` UUID — so the lookup missed, the library never loaded, and
  `metadata_writeback_enabled` read as false. That silently broke the
  apply→wait-for-rescan flow (the dialog closed onto a stale issue page).
  The read endpoint now accepts a slug **or** a UUID.

## [0.7.4] - 2026-05-29

### Fixed

- **Candidate cover images failed to load in the fetch-metadata view.** The
  service worker's cross-origin guard was a no-op (serwist's `defaultCache`
  registered a second fetch listener that still intercepted provider covers);
  the resulting opaque cross-origin response is incompatible with the
  document's `COEP: credentialless`, so the browser blocked the images
  (`NS_ERROR_INTERCEPTION_FAILED`). The SW now hands cross-origin requests to
  the browser's native loader. Existing clients pick up the fix on the next
  service-worker update (hard refresh / close all tabs).

## [0.7.3] - 2026-05-29

### Added

- **"Re-download missing variant covers" button** in the admin Metadata
  dashboard. Triggers the variant-cover backfill (previously API-only) to
  recover provider covers whose local file is missing, looping in batches
  and reporting any that can't be refetched (stale provider URL).

### Changed

- **Error and 404 pages rebuilt** to be theme-aware and on-brand, replacing
  the legacy top-bar shell. A shared `StatusScreen`/`StatusCard` now backs the
  404, the per-area error boundaries, a new root-level not-found, and a new
  `global-error` boundary that catches root-layout crashes.

### Fixed

- **Page title wrapped despite available space.** The page header now extends
  on one line (ellipsizing only when genuinely out of room), matching the
  reading-list header instead of breaking onto two lines.
- **Renaming a page left a dead sidebar link.** The left nav is rendered in the
  server layout, which soft navigation preserved — so its link kept pointing at
  the old slug and 404'd. Renames now refresh the layout so the link updates.

## [0.7.2] - 2026-05-29

### Added

- **Page-editor image adjustments.** The archive page editor can now apply
  non-destructive image transforms per page — brightness/contrast, levels
  clip, sharpen (unsharp mask), despeckle (median filter), and crop — with a
  live canvas preview and a draggable crop box. Transforms are applied at
  archive-rewrite time across CBZ/CBT/CBR, after rotation and before
  re-encode; pages needing no encode still stream-copy verbatim. Frontend and
  backend share an identical transform chain for preview/output parity.
- **Loading-skeleton framework, rebuilt per surface.** Each area now renders a
  shape-matched skeleton inside its real shell instead of one generic cover
  grid in the legacy auth shell: home rails, series detail (hero + stats +
  tabs + issue grid), bookmarks, collections, admin (header + tabs/table),
  and settings (form cards). The top-level fallback is now shell-agnostic.

### Fixed

- **Reader loading flash on iPad.** The reader inherited the library's
  light/cover-grid loading fallback, flashing white before the dark reader
  painted. It now has its own dark, reader-shaped skeleton driven by a shared
  `--reader-bg` token, so the background can't drift between skeleton and
  reader. The reader's server-side prefetches (`/progress`, `/auth/me`) now
  run concurrently, shortening time-to-reader.
- **Variant covers wiped by the nightly orphan sweep.** Downloaded provider
  covers live under `thumbs/issues/…`; the thumbnail orphan sweep read
  `issues` as an issue id and `remove_dir_all`'d the whole tree every night,
  leaving "cover unavailable" 404s and gray gallery boxes. The sweep now skips
  the reserved tree and reclaims only covers of genuinely inactive issues; the
  variant-cover backfill re-downloads rows whose file went missing.
- **Page rename navigated to a 404.** Renaming a custom page reallocates its
  slug, but the post-rename refresh re-rendered the stale `/pages/<old-slug>`
  URL and hit `notFound()`. The rename now navigates to the new slug when on
  the page's detail route. Long page titles also wrap instead of truncating.

### Removed

- Dropped the vestigial `metadata_run_candidate.dismissed_at` column.

[Unreleased]: https://github.com/mbryantms/folio/compare/v0.9.5...HEAD
[0.9.5]: https://github.com/mbryantms/folio/compare/v0.9.4...v0.9.5
[0.9.4]: https://github.com/mbryantms/folio/compare/v0.9.3...v0.9.4
[0.9.3]: https://github.com/mbryantms/folio/compare/v0.9.2...v0.9.3
[0.9.2]: https://github.com/mbryantms/folio/compare/v0.9.1...v0.9.2
[0.9.1]: https://github.com/mbryantms/folio/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/mbryantms/folio/compare/v0.8.1...v0.9.0
[0.8.1]: https://github.com/mbryantms/folio/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/mbryantms/folio/compare/v0.7.23...v0.8.0
[0.7.21]: https://github.com/mbryantms/folio/compare/v0.7.20...v0.7.21
[0.7.20]: https://github.com/mbryantms/folio/compare/v0.7.19...v0.7.20
[0.7.19]: https://github.com/mbryantms/folio/compare/v0.7.18...v0.7.19
[0.7.18]: https://github.com/mbryantms/folio/compare/v0.7.17...v0.7.18
[0.7.15]: https://github.com/mbryantms/folio/compare/v0.7.14...v0.7.15
[0.7.14]: https://github.com/mbryantms/folio/compare/v0.7.13...v0.7.14
[0.7.13]: https://github.com/mbryantms/folio/compare/v0.7.12...v0.7.13
[0.7.12]: https://github.com/mbryantms/folio/compare/v0.7.11...v0.7.12
[0.7.11]: https://github.com/mbryantms/folio/compare/v0.7.10...v0.7.11
[0.7.10]: https://github.com/mbryantms/folio/compare/v0.7.9...v0.7.10
[0.7.9]: https://github.com/mbryantms/folio/compare/v0.7.8...v0.7.9
[0.7.8]: https://github.com/mbryantms/folio/compare/v0.7.7...v0.7.8
[0.7.7]: https://github.com/mbryantms/folio/compare/v0.7.6...v0.7.7
[0.7.6]: https://github.com/mbryantms/folio/compare/v0.7.5...v0.7.6
[0.7.5]: https://github.com/mbryantms/folio/compare/v0.7.4...v0.7.5
[0.7.4]: https://github.com/mbryantms/folio/compare/v0.7.3...v0.7.4
[0.7.3]: https://github.com/mbryantms/folio/compare/v0.7.2...v0.7.3
[0.7.2]: https://github.com/mbryantms/folio/compare/v0.7.1...v0.7.2

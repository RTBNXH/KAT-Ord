use {super::*, clap::ValueEnum};

#[derive(Default, ValueEnum, Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Chain {
  #[default]
  #[value(alias("main"))]
  Mainnet,
  Regtest,
  Signet,
  #[value(alias("test"))]
  Testnet,
  Testnet4,
  /// Killah•Audio•Tools (KAT), DeWayn's Bitcoin fork. Currently targets
  /// the KAT regtest network for development: the KAT node reports the
  /// "regtest" RPC chain string and regtest uses Bitcoin regtest address
  /// format (see `network()`), so ord can represent its addresses. KAT
  /// mainnet (kat1 addresses) needs mainnet ord support in a later step.
  Kat,
}

impl Chain {
  pub(crate) fn network(self) -> Network {
    self.into()
  }

  pub(crate) fn bech32_hrp(self) -> KnownHrp {
    match self {
      Self::Mainnet => KnownHrp::Mainnet,
      Self::Regtest => KnownHrp::Regtest,
      Self::Signet | Self::Testnet | Self::Testnet4 => KnownHrp::Testnets,
      // KAT regtest addresses are bcrt addresses (see the `Network`
      // conversion above); KAT mainnet's kat1 HRP is not representable
      // in rust-bitcoin.
      Self::Kat => KnownHrp::Regtest,
    }
  }

  pub(crate) fn default_rpc_port(self) -> u16 {
    match self {
      Self::Mainnet => 8332,
      Self::Regtest => 18443,
      Self::Signet => 38332,
      Self::Testnet => 18332,
      Self::Testnet4 => 48332,
      // KAT regtest RPC port (decisions.md: ports 29333/19333/49333/
      // 39333/19444 P2P, 29332/19332/49332/39332/19443 RPC).
      Self::Kat => 19443,
    }
  }

  pub(crate) fn inscription_content_size_limit(self) -> Option<usize> {
    match self {
      Self::Mainnet | Self::Regtest | Self::Kat => None,
      Self::Testnet | Self::Testnet4 | Self::Signet => Some(1024),
    }
  }

  pub(crate) fn first_inscription_height(self) -> u32 {
    match self {
      Self::Mainnet => 767430,
      Self::Regtest => 0,
      Self::Signet => 112402,
      Self::Testnet => 2413343,
      Self::Testnet4 => 0,
      Self::Kat => 0,
    }
  }

  pub(crate) fn first_rune_height(self) -> u32 {
    Rune::first_rune_height(self.into())
  }

  pub(crate) fn jubilee_height(self) -> u32 {
    match self {
      Self::Mainnet => 824544,
      Self::Regtest => 110,
      Self::Signet => 175392,
      Self::Testnet => 2544192,
      Self::Testnet4 => 0,
      Self::Kat => 0,
    }
  }

  pub(crate) fn genesis_block(self) -> Block {
    match self {
      Self::Kat => {
        // KAT regtest genesis block, fetched from the forked node
        // (`bitcoin-cli getblock 0`) and verified against the Step 2
        // record: hash
        // 52244effc0295b498697a67ca9fae4d9834f5100933cef4c43a66499a08ccce4,
        // merkle ce616b2af3384345925d6a7ad42f304888da902199000c2ef69a294446d7fa46.
        const KAT_REGTEST_GENESIS_HEX: &str = "01000000000000000000000000000000000000000000000000000000000000000000000046fad74644299af62e0c00992190da8848302fd47a6a5d92454338f32a6b61cef40c0c6bffff7f20000000000101000000010000000000000000000000000000000000000000000000000000000000000000ffffffff6204ffff001d01044c5932392f4e6f762f3230323620e28094204e65787420487573746c652073696e636520313939372c206f6e65206d616e206275696c7420686973206f776e20636861696e2c206e6f207065726d697373696f6e2061736b65642effffffff01807c814a00000000434104436bb384b3bf16838350ce7cb12616c136acc0ad430d395082c4fdc3bea2c03d5f6a29db04c8fbd7ff2c634d6c6d33c93aa593ddb736878983de8506f57e737bac00000000";
        consensus::deserialize(&hex::decode(KAT_REGTEST_GENESIS_HEX).unwrap()).unwrap()
      }
      _ => bitcoin::blockdata::constants::genesis_block(self.network()),
    }
  }

  pub(crate) fn genesis_coinbase_outpoint(self) -> OutPoint {
    OutPoint {
      txid: self.genesis_block().coinbase().unwrap().compute_txid(),
      vout: 0,
    }
  }

  pub(crate) fn address_from_script(self, script: &Script) -> Result<Address, SnafuError> {
    Address::from_script(script, self.network()).snafu_context(error::AddressConversion)
  }

  pub(crate) fn join_with_data_dir(self, data_dir: impl AsRef<Path>) -> PathBuf {
    match self {
      Self::Mainnet => data_dir.as_ref().to_owned(),
      Self::Regtest => data_dir.as_ref().join("regtest"),
      Self::Signet => data_dir.as_ref().join("signet"),
      Self::Testnet => data_dir.as_ref().join("testnet3"),
      Self::Testnet4 => data_dir.as_ref().join("testnet4"),
      Self::Kat => data_dir.as_ref().join("kat"),
    }
  }

  /// Subsidy halving interval in blocks for this chain. KAT halves every
  /// 840,000 blocks (decisions.md Q3); Bitcoin chains use 210,000.
  pub(crate) fn halving_interval(self) -> u32 {
    match self {
      Self::Kat => 840_000,
      _ => SUBSIDY_HALVING_INTERVAL,
    }
  }

  /// Minimum rune value that may be etched at `height` on this chain.
  /// KAT's name-unlock cadence follows its halving interval: one letter
  /// per 70,000 blocks (840,000 / 12); all 13-letter names are etchable
  /// from height 0, 12-letter names from 70,000, and everything by
  /// 840,000.
  pub(crate) fn rune_minimum_at_height(self, height: Height) -> Rune {
    Rune::minimum_at_height_with(self.first_rune_height(), self.halving_interval(), height)
  }

  /// Height at which `rune` becomes etchable on this chain, if ever.
  pub(crate) fn rune_unlock_height(self, rune: Rune) -> Option<Height> {
    rune.unlock_height_with(self.first_rune_height(), self.halving_interval())
  }
}

impl From<Chain> for Network {
  fn from(chain: Chain) -> Network {
    match chain {
      Chain::Mainnet => Network::Bitcoin,
      Chain::Regtest => Network::Regtest,
      Chain::Signet => Network::Signet,
      Chain::Testnet => Network::Testnet,
      Chain::Testnet4 => Network::Testnet4,
      // KAT regtest uses Bitcoin's regtest address format (bcrt HRP,
      // testnet base58/xpub prefixes) so rust-bitcoin can represent its
      // addresses at all: the crate has a closed `Network` enum and a
      // closed `KnownHrp`, and cannot parse krt/kat addresses. See
      // STEP3-NOTES.md.
      Chain::Kat => Network::Regtest,
    }
  }
}

impl Display for Chain {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(
      f,
      "{}",
      match self {
        Self::Mainnet => "mainnet",
        Self::Regtest => "regtest",
        Self::Signet => "signet",
        Self::Testnet => "testnet",
        Self::Testnet4 => "testnet4",
        Self::Kat => "kat",
      }
    )
  }
}

impl FromStr for Chain {
  type Err = SnafuError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "mainnet" => Ok(Self::Mainnet),
      "regtest" => Ok(Self::Regtest),
      "signet" => Ok(Self::Signet),
      "testnet" => Ok(Self::Testnet),
      "testnet4" => Ok(Self::Testnet4),
      "kat" => Ok(Self::Kat),
      _ => Err(SnafuError::InvalidChain {
        chain: s.to_string(),
      }),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    assert_eq!("mainnet".parse::<Chain>().unwrap(), Chain::Mainnet);
    assert_eq!("regtest".parse::<Chain>().unwrap(), Chain::Regtest);
    assert_eq!("signet".parse::<Chain>().unwrap(), Chain::Signet);
    assert_eq!("testnet".parse::<Chain>().unwrap(), Chain::Testnet);
    assert_eq!("testnet4".parse::<Chain>().unwrap(), Chain::Testnet4);
    assert_eq!("kat".parse::<Chain>().unwrap(), Chain::Kat);
    assert_eq!(
      "foo".parse::<Chain>().unwrap_err().to_string(),
      "Invalid chain `foo`"
    );
  }

  #[test]
  fn kat_regtest_genesis_block() {
    // Fetched from the forked node; must match the Step 2 record exactly.
    let block = Chain::Kat.genesis_block();
    assert_eq!(
      block.block_hash().to_string(),
      "52244effc0295b498697a67ca9fae4d9834f5100933cef4c43a66499a08ccce4"
    );
    assert_eq!(
      block.header.merkle_root.to_string(),
      "ce616b2af3384345925d6a7ad42f304888da902199000c2ef69a294446d7fa46"
    );
  }

  #[test]
  fn kat_rune_minimum_at_height() {
    // KAT halving interval is 840,000 blocks, so one letter unlocks per
    // 70,000 blocks: all 13-letter names are etchable from height 0,
    // 12-letter names from 70,000, and everything by 840,000.
    assert_eq!(
      Chain::Kat.rune_minimum_at_height(Height(0)),
      Rune::minimum_at_height_with(0, 840_000, Height(0))
    );
    assert_eq!(
      Chain::Kat.rune_minimum_at_height(Height(0)).to_string(),
      "ZZZTMGXWFSYU"
    );
    assert_eq!(
      Chain::Kat.rune_minimum_at_height(Height(70_000)).to_string(),
      "ZZZTMGXWFSZ"
    );
    assert_eq!(Chain::Kat.rune_minimum_at_height(Height(840_000)), Rune(0));
    // RTBNXH•GENESIS is a 13-letter name, so it is etchable from height
    // 0; it is seeded in the index anyway (see index.rs), mirroring
    // mainnet's UNCOMMON•GOODS seeding.
    let genesis: Rune = "RTBNXHGENESIS".parse().unwrap();
    assert_eq!(genesis.0, 1791491535225194288);
    assert_eq!(
      "RTBNXH•GENESIS".parse::<SpacedRune>().unwrap(),
      SpacedRune {
        rune: genesis,
        spacers: 32
      }
    );
    assert!(genesis >= Chain::Kat.rune_minimum_at_height(Height(0)));
    assert_eq!(Chain::Kat.rune_unlock_height(genesis), Some(Height(0)));
  }
}

use super::*;

pub fn address() -> Result<SocketAddr> {
  let address = match env::var(ADDRESS_ENV) {
    Ok(address) => address,
    Err(env::VarError::NotPresent) => ADDRESS.into(),
    Err(source) => {
      return Err(source).context(error::Variable { name: ADDRESS_ENV });
    }
  };

  address
    .parse()
    .context(error::Address { address: &address })
}

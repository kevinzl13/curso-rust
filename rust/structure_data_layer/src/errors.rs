use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigMasterError {
	#[error("no se puedo leer el archivo de configuracion {0}")]
	Io(#[from] std::io::Error),

	#[error("No se pudo analizar la configuracion {0}")]
	Parse(#[from] serde_json::Error),
}

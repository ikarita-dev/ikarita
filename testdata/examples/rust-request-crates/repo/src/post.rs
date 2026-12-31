use lapin::{Connection, ConnectionProperties};

use crate::error::Error;

/// Tells the vans that a parcel is there.
pub async fn tell() -> Result<(), Error> {
    let connection = Connection::connect("amqp://localhost", ConnectionProperties::default()).await?;
    connection.create_channel().await?;
    Ok(())
}

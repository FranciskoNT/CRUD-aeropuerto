use anchor_lang::prelude::*;

declare_id!("13F3S8CG4gPwchGafarBiwYEUs2V2S8Xy5eYXfCdhhdS");

#[program]
pub mod aeropuerto {
    use super::*;

    pub fn crear_pasajero(
        ctx: Context<CrearPasajero>,
        id: u64,
        nombre: String,
        apellido: String,
        origen: String,
        destino: String,
        clase: String,
        equipaje: u64,
    ) -> Result<()> {
        let pasajero = &mut ctx.accounts.pasajero;

        pasajero.id = id;
        pasajero.owner = *ctx.accounts.usuario.key;
        pasajero.nombre = nombre;
        pasajero.apellido = apellido;
        pasajero.origen = origen;
        pasajero.destino = destino;
        pasajero.clase = clase.clone();
        pasajero.equipaje = equipaje;
        pasajero.total = calcular_total(&clase, equipaje);

        Ok(())
    }

    pub fn editar_pasajero(
        ctx: Context<EditarPasajero>,
        _id: u64,
        nombre: String,
        apellido: String,
        origen: String,
        destino: String,
        clase: String,
        equipaje: u64,
    ) -> Result<()> {
        let pasajero = &mut ctx.accounts.pasajero;

        pasajero.nombre = nombre;
        pasajero.apellido = apellido;
        pasajero.origen = origen;
        pasajero.destino = destino;
        pasajero.clase = clase.clone();
        pasajero.equipaje = equipaje;
        pasajero.total = calcular_total(&clase, equipaje);

        Ok(())
    }

    pub fn eliminar_pasajero(_ctx: Context<EliminarPasajero>, _id: u64) -> Result<()> {
        Ok(())
    }
}

#[account]
pub struct Pasajero {
    pub id: u64,
    pub owner: Pubkey,
    pub nombre: String,
    pub apellido: String,
    pub origen: String,
    pub destino: String,
    pub clase: String,
    pub equipaje: u64,
    pub total: u64,
}

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct CrearPasajero<'info> {
    #[account(
        init,
        payer = usuario,
        space = 8 + 200,
        seeds = [b"pasajero", usuario.key().as_ref(), &id.to_le_bytes()],
        bump
    )]
    pub pasajero: Account<'info, Pasajero>,

    #[account(mut)]
    pub usuario: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct EditarPasajero<'info> {
    #[account(
        mut,
        seeds = [b"pasajero", owner.key().as_ref(), &id.to_le_bytes()],
        bump,
        has_one = owner
    )]
    pub pasajero: Account<'info, Pasajero>,

    pub owner: Signer<'info>,
}

#[derive(Accounts)]
#[instruction(id: u64)]
pub struct EliminarPasajero<'info> {
    #[account(
        mut,
        close = owner,
        seeds = [b"pasajero", owner.key().as_ref(), &id.to_le_bytes()],
        bump,
        has_one = owner
    )]
    pub pasajero: Account<'info, Pasajero>,

    #[account(mut)]
    pub owner: Signer<'info>,
}

fn multa(equipaje: u64) -> u64 {
    if equipaje <= 10 {
        0
    } else {
        let exceso = equipaje - 10;
        let bloques = (exceso + 1) / 2;
        bloques * 15
    }
}

fn calcular_total(clase: &str, equipaje: u64) -> u64 {
    let base = match clase {
        "Turista" => 100,
        "Ejecutiva" => 250,
        "VIP" => 500,
        _ => 100,
    };

    base + multa(equipaje)
}

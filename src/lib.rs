use anchor_lang::prelude::*;

// ID del programa (se genera automáticamente al hacer build)
declare_id!("E79wZfr1vpZNvwc413Wsdfc93GV7T4YCJEtp4xtcs4su");

#[program]
pub mod gestion_coches {
    use super::*;

    //////////////////////////// Instrucción: Crear Persona /////////////////////////////////////
    /*
    Crea una cuenta tipo PDA donde se almacenará la información de una persona
    junto con su lista de coches.

    Parámetros:
        * nombre -> nombre de la persona (String)
    */
    pub fn crear_persona(ctx: Context<NuevaPersona>, nombre: String) -> Result<()> {
        let owner_id = ctx.accounts.owner.key();
        msg!("Owner: {}", owner_id);

        let coches: Vec<Coche> = Vec::new();

        ctx.accounts.persona.set_inner(Persona {
            owner: owner_id,
            nombre,
            coches,
        });

        Ok(())
    }

    //////////////////////////// Instrucción: Agregar Coche /////////////////////////////////////
    /*
    Agrega un coche al vector de coches de la persona.

    Parámetros:
        * marca -> marca del coche (String)
        * modelo -> modelo del coche (String)
    */
    pub fn agregar_coche(
        ctx: Context<ModificarCoche>,
        marca: String,
        modelo: String,
    ) -> Result<()> {

        require!(
            ctx.accounts.persona.owner == ctx.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let coche = Coche {
            marca,
            modelo,
        };

        ctx.accounts.persona.coches.push(coche);

        Ok(())
    }

    //////////////////////////// Instrucción: Eliminar Coche /////////////////////////////////////
    /*
    Elimina un coche a partir de su modelo.
    */
    pub fn eliminar_coche(
        ctx: Context<ModificarCoche>,
        modelo: String,
    ) -> Result<()> {

        require!(
            ctx.accounts.persona.owner == ctx.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let coches = &mut ctx.accounts.persona.coches;

        for i in 0..coches.len() {
            if coches[i].modelo == modelo {
                coches.remove(i);
                msg!("Coche eliminado: {}", modelo);
                return Ok(());
            }
        }

        Err(Errores::CocheNoExiste.into())
    }

    //////////////////////////// Instrucción: Ver Coches /////////////////////////////////////
    /*
    Muestra todos los coches registrados en logs.
    */
    pub fn ver_coches(ctx: Context<ModificarCoche>) -> Result<()> {

        require!(
            ctx.accounts.persona.owner == ctx.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        msg!("Lista de coches: {:#?}", ctx.accounts.persona.coches);

        Ok(())
    }

    //////////////////////////// Instrucción: Actualizar Coche /////////////////////////////////////
    /*
    Actualiza los datos de un coche existente.
    */
    pub fn actualizar_coche(
        ctx: Context<ModificarCoche>,
        modelo: String,
        nueva_marca: String,
        nuevo_modelo: String,
    ) -> Result<()> {

        require!(
            ctx.accounts.persona.owner == ctx.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let coches = &mut ctx.accounts.persona.coches;

        for i in 0..coches.len() {
            if coches[i].modelo == modelo {
                coches[i].marca = nueva_marca;
                coches[i].modelo = nuevo_modelo;

                msg!("Coche actualizado");
                return Ok(());
            }
        }

        Err(Errores::CocheNoExiste.into())
    }
}

//////////////////////////// Códigos de Error /////////////////////////////////////
#[error_code]
pub enum Errores {
    #[msg("No eres el propietario")]
    NoEresElOwner,
    #[msg("El coche no existe")]
    CocheNoExiste,
}

//////////////////////////// Cuenta Principal /////////////////////////////////////
#[account]
#[derive(InitSpace)]
pub struct Persona {
    pub owner: Pubkey,

    #[max_len(50)]
    pub nombre: String,

    #[max_len(10)]
    pub coches: Vec<Coche>,
}

//////////////////////////// Struct Interno /////////////////////////////////////
#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace, Debug, PartialEq)]
pub struct Coche {
    #[max_len(30)]
    pub marca: String,

    #[max_len(30)]
    pub modelo: String,
}

//////////////////////////// Contexto: Crear Persona /////////////////////////////////////
#[derive(Accounts)]
pub struct NuevaPersona<'info> {

    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = Persona::INIT_SPACE + 8,
        seeds = [b"persona", owner.key().as_ref()],
        bump
    )]
    pub persona: Account<'info, Persona>,

    pub system_program: Program<'info, System>,
}

//////////////////////////// Contexto: Modificar Coches /////////////////////////////////////
#[derive(Accounts)]
pub struct ModificarCoche<'info> {

    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [b"persona", owner.key().as_ref()],
        bump
    )]
    pub persona: Account<'info, Persona>,
}
const anchor = require("@coral-xyz/anchor");

const main = async () => {
  
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.GestionCoches;

  const wallet = provider.wallet;

  console.log("Wallet:", wallet.publicKey.toString());

  const [personaPDA] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("persona"), wallet.publicKey.toBuffer()],
    program.programId
  );

  console.log("PDA:", personaPDA.toString());

  await program.methods
    .crearPersona("Javier")
    .accounts({
      owner: wallet.publicKey,
      persona: personaPDA,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .rpc();

  console.log("✅ Persona creada");


  await program.methods
    .agregarCoche("Toyota", "Corolla")
    .accounts({
      owner: wallet.publicKey,
      persona: personaPDA,
    })
    .rpc();

  console.log("✅ Coche agregado");


  let cuenta = await program.account.persona.fetch(personaPDA);
  console.log("📚 Coches:", cuenta.coches);


  await program.methods
    .actualizarCoche("Corolla", "Honda", "Civic")
    .accounts({
      owner: wallet.publicKey,
      persona: personaPDA,
    })
    .rpc();

  console.log("✏️ Coche actualizado");

  
  await program.methods
    .eliminarCoche("Civic")
    .accounts({
      owner: wallet.publicKey,
      persona: personaPDA,
    })
    .rpc();

  console.log("🗑️ Coche eliminado");


  cuenta = await program.account.persona.fetch(personaPDA);
  console.log("📚 Coches finales:", cuenta.coches);
};

main();
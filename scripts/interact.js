const anchor = require("@anchor-lang/core");
const { mkdirSync, readFileSync, writeFileSync } = require("node:fs");
const { resolve } = require("node:path");

async function main() {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const idlPath = resolve(__dirname, "..", "target", "idl", "solana_listo_escrow.json");
  const idl = JSON.parse(readFileSync(idlPath, "utf8"));
  const program = new anchor.Program(idl, provider);

  const seller = provider.wallet.publicKey;
  const buyer = anchor.web3.Keypair.generate();

  const [escrowPda] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("escrow"), seller.toBuffer(), buyer.publicKey.toBuffer()],
    program.programId,
  );

  const amount = new anchor.BN(1_000_000);

  const initializeSignature = await program.methods
    .initialize(amount)
    .accounts({
      escrow: escrowPda,
      seller: seller,
      buyer: buyer.publicKey,
      systemProgram: anchor.web3.SystemProgram.programId,
    })
    .rpc();

  const confirmSignature = await program.methods
    .confirmDelivery()
    .accounts({
      escrow: escrowPda,
      buyer: buyer.publicKey,
      seller: seller,
    })
    .signers([buyer])
    .rpc();

  const releaseSignature = await program.methods
    .release()
    .accounts({
      escrow: escrowPda,
      seller: seller,
      buyer: buyer.publicKey,
    })
    .rpc();

  const escrowAccount = await program.account.escrow.fetch(escrowPda);
  const clusterSuffix = "?cluster=devnet";
  const report = {
    programId: program.programId.toBase58(),
    seller: seller.toBase58(),
    buyer: buyer.publicKey.toBase58(),
    escrowPda: escrowPda.toBase58(),
    amount: escrowAccount.amount.toString(),
    status: Object.keys(escrowAccount.status)[0],
    initializeSignature,
    confirmDeliverySignature: confirmSignature,
    releaseSignature,
    deployExplorer: `https://explorer.solana.com/address/${program.programId.toBase58()}${clusterSuffix}`,
    initializeExplorer: `https://explorer.solana.com/tx/${initializeSignature}${clusterSuffix}`,
    confirmDeliveryExplorer: `https://explorer.solana.com/tx/${confirmSignature}${clusterSuffix}`,
    releaseExplorer: `https://explorer.solana.com/tx/${releaseSignature}${clusterSuffix}`,
  };

  const submissionDir = resolve(__dirname, "..", "submission");
  mkdirSync(submissionDir, { recursive: true });
  writeFileSync(
    resolve(submissionDir, "devnet-artifacts.json"),
    `${JSON.stringify(report, null, 2)}\n`,
  );

  console.log(JSON.stringify(report, null, 2));
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});

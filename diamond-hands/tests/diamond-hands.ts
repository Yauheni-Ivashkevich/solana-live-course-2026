import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { DiamondHands } from "../target/types/diamond_hands";
import { expect } from "chai";

describe("diamond-hands", () => {
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.DiamondHands as Program<DiamondHands>;
  const provider = anchor.getProvider();

  // Вычисляем адрес PDA на клиенте по сидам ("counter" + pubkey пользователя)
  const [counterPda] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("counter"), provider.publicKey.toBuffer()],
    program.programId
  );

  it("Initializes the counter PDA", async () => {
    await program.methods
      .initialize()
      .accounts({
        user: provider.publicKey,
      })
      .rpc();

    const account = await program.account.counterAccount.fetch(counterPda);
    expect(account.count.toNumber()).to.equal(0);
  });

  it("Increments the counter", async () => {
    await program.methods
      .increment()
      .accounts({
        counter: counterPda,
        user: provider.publicKey,
      })
      .rpc();

    const account = await program.account.counterAccount.fetch(counterPda);
    expect(account.count.toNumber()).to.equal(1);
  });
});

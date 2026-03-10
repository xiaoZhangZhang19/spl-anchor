import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PxsolSplAnchor } from "../target/types/pxsol_spl_anchor";
import {
  getAssociatedTokenAddressSync,
  TOKEN_2022_PROGRAM_ID,
  ASSOCIATED_TOKEN_PROGRAM_ID,
  createInitializeMint2Instruction,
  createMintToInstruction,
  getMintLen,
  createAssociatedTokenAccountIdempotentInstruction
} from "@solana/spl-token";

describe("pxsol-spl-anchor", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.pxsolSplAnchor as Program<PxsolSplAnchor>;
  const provider = anchor.AnchorProvider.env();

  const mana = program.programId;

  it("Airdrop tokens to user", async () => {
    const user = anchor.web3.Keypair.generate();
    await provider.connection.confirmTransaction(await provider.connection.requestAirdrop(
      user.publicKey,
      anchor.web3.LAMPORTS_PER_SOL
    ));

    const mint = anchor.web3.Keypair.generate();
    const mintSize = getMintLen([]);
    const mintRent = await provider.connection.getMinimumBalanceForRentExemption(mintSize);
    await provider.sendAndConfirm(new anchor.web3.Transaction().add(
      anchor.web3.SystemProgram.createAccount({
        fromPubkey: user.publicKey,
        newAccountPubkey: mint.publicKey,
        space: mintSize,
        lamports: mintRent,
        programId: TOKEN_2022_PROGRAM_ID,
      }),
      createInitializeMint2Instruction(
        mint.publicKey,
        9,
        user.publicKey,
        user.publicKey,
        TOKEN_2022_PROGRAM_ID
      )
    ), [user, mint]);

    const manaAuth = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from([])],
      mana
    )[0];
    const manaSpla = getAssociatedTokenAddressSync(
      mint.publicKey,
      manaAuth,
      true,
      TOKEN_2022_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID
    );
    await provider.sendAndConfirm(new anchor.web3.Transaction().add(
      createAssociatedTokenAccountIdempotentInstruction(
        user.publicKey,
        manaSpla,
        manaAuth,
        mint.publicKey,
        TOKEN_2022_PROGRAM_ID,
        ASSOCIATED_TOKEN_PROGRAM_ID
      ),
      createMintToInstruction(
        mint.publicKey,
        manaSpla,
        user.publicKey,
        100_000_000_000,
        [],
        TOKEN_2022_PROGRAM_ID
      )
    ), [user]);

    const userSpla = getAssociatedTokenAddressSync(
      mint.publicKey,
      user.publicKey,
      false,
      TOKEN_2022_PROGRAM_ID,
      ASSOCIATED_TOKEN_PROGRAM_ID
    );

    await provider.connection.confirmTransaction(await program.methods
      .airdrop()
      .accounts({
        user: user.publicKey,
        userSpla: userSpla,
        mana: mana,
        manaAuth: manaAuth,
        manaSpla: manaSpla,
        mint: mint.publicKey,
        tokenProgram: TOKEN_2022_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([user])
      .rpc());

    const userInfo = await provider.connection.getTokenAccountBalance(userSpla);
    if (Number(userInfo.value.amount) !== 5_000_000_000) {
      throw new Error('Fail');
    }
  });
});

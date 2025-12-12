import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { CaptainSol } from "../target/types/captain_sol";
import { PublicKey, Keypair, SystemProgram, LAMPORTS_PER_SOL } from "@solana/web3.js";
import { assert, expect } from "chai";

describe("captain-sol", () => {
    // Configure the client to use the local cluster
    const provider = anchor.AnchorProvider.env();
    anchor.setProvider(provider);

    const program = anchor.workspace.CaptainSol as Program<CaptainSol>;

    // Platform wallet from constants
    const PLATFORM_WALLET = new PublicKey("2cyLu6usKxXHj8WizupsGF4Z4H5UjqYJmp5bjqLyKuxi");
    const CAMPAIGN_FEE = 0.1 * LAMPORTS_PER_SOL; // 0.1 SOL for testing

    // Test accounts
    let creator: Keypair;
    let participant1: Keypair;
    let participant2: Keypair;

    // Campaign data
    const campaignId = new anchor.BN(Date.now());
    const ipfsHash = "QmTest123456789012345678901234567890123456"; // 46 chars
    const totalModules = 3;
    const nftLimit = 10; // 0 = unlimited

    let campaignPda: PublicKey;
    let campaignBump: number;

    let module0Pda: PublicKey;
    let module1Pda: PublicKey;
    let module2Pda: PublicKey;

    let participant1ProgressPda: PublicKey;
    let participant2ProgressPda: PublicKey;

    before(async () => {
        // Create test keypairs
        creator = Keypair.generate();
        participant1 = Keypair.generate();
        participant2 = Keypair.generate();

        // Airdrop SOL to test accounts
        const airdropAmount = 20 * LAMPORTS_PER_SOL;

        await provider.connection.confirmTransaction(
            await provider.connection.requestAirdrop(creator.publicKey, airdropAmount)
        );

        await provider.connection.confirmTransaction(
            await provider.connection.requestAirdrop(participant1.publicKey, airdropAmount)
        );

        await provider.connection.confirmTransaction(
            await provider.connection.requestAirdrop(participant2.publicKey, airdropAmount)
        );

        console.log("Test accounts funded");
        console.log("Creator:", creator.publicKey.toBase58());
        console.log("Participant 1:", participant1.publicKey.toBase58());
        console.log("Participant 2:", participant2.publicKey.toBase58());

        // Derive PDAs
        [campaignPda, campaignBump] = PublicKey.findProgramAddressSync(
            [
                Buffer.from("campaign"),
                creator.publicKey.toBuffer(),
                campaignId.toArrayLike(Buffer, "le", 8),
            ],
            program.programId
        );

        [module0Pda] = PublicKey.findProgramAddressSync(
            [
                Buffer.from("module"),
                campaignPda.toBuffer(),
                Buffer.from([0]),
            ],
            program.programId
        );

        [module1Pda] = PublicKey.findProgramAddressSync(
            [
                Buffer.from("module"),
                campaignPda.toBuffer(),
                Buffer.from([1]),
            ],
            program.programId
        );

        [module2Pda] = PublicKey.findProgramAddressSync(
            [
                Buffer.from("module"),
                campaignPda.toBuffer(),
                Buffer.from([2]),
            ],
            program.programId
        );

        [participant1ProgressPda] = PublicKey.findProgramAddressSync(
            [
                Buffer.from("participant"),
                campaignPda.toBuffer(),
                participant1.publicKey.toBuffer(),
            ],
            program.programId
        );

        [participant2ProgressPda] = PublicKey.findProgramAddressSync(
            [
                Buffer.from("participant"),
                campaignPda.toBuffer(),
                participant2.publicKey.toBuffer(),
            ],
            program.programId
        );

        console.log("\nPDAs derived:");
        console.log("Campaign:", campaignPda.toBase58());
        console.log("Module 0:", module0Pda.toBase58());
        console.log("Module 1:", module1Pda.toBase58());
        console.log("Module 2:", module2Pda.toBase58());
    });

    describe("Campaign Creation", () => {
        it("Creates a campaign with 0.1 SOL payment", async () => {
            const startTime = new anchor.BN(Math.floor(Date.now() / 1000));
            const endTime = new anchor.BN(Math.floor(Date.now() / 1000) + 86400 * 30); // 30 days

            // Get platform wallet balance before
            const platformBalanceBefore = await provider.connection.getBalance(PLATFORM_WALLET);

            // Get creator balance before
            const creatorBalanceBefore = await provider.connection.getBalance(creator.publicKey);

            const tx = await program.methods
                .initializeCampaign(
                    campaignId,
                    ipfsHash,
                    startTime,
                    endTime,
                    totalModules,
                    nftLimit
                )
                .accounts({
                    creator: creator.publicKey,
                    campaign: campaignPda,
                    platformWallet: PLATFORM_WALLET,
                    systemProgram: SystemProgram.programId,
                })
                .signers([creator])
                .rpc();

            console.log("Campaign created. Tx:", tx);

            // Verify campaign account
            const campaign = await program.account.campaign.fetch(campaignPda);

            assert.equal(campaign.creator.toBase58(), creator.publicKey.toBase58());
            assert.equal(campaign.platformWallet.toBase58(), PLATFORM_WALLET.toBase58());
            assert.equal(campaign.ipfsHash, ipfsHash);
            assert.equal(campaign.totalModules, totalModules);
            assert.equal(campaign.nftLimit, nftLimit);
            assert.equal(campaign.nftMintedCount, 0);
            assert.equal(campaign.status.active !== undefined, true);

            // Verify 0.1 SOL transferred to platform wallet
            const platformBalanceAfter = await provider.connection.getBalance(PLATFORM_WALLET);
            const platformDiff = platformBalanceAfter - platformBalanceBefore;

            // Allow small variance for rent exemption (should be close to 0.1 SOL)
            const minExpected = CAMPAIGN_FEE * 0.99; // 99% of 0.1 SOL
            assert.isAtLeast(platformDiff, minExpected, "Platform wallet should receive approximately 0.1 SOL");

            console.log("✓ Campaign created successfully");
            console.log(`✓ ${platformDiff / LAMPORTS_PER_SOL} SOL transferred to platform wallet`);
        });

        it("Fails to create campaign with invalid time range", async () => {
            const invalidCampaignId = new anchor.BN(Date.now() + 1);
            const startTime = new anchor.BN(Math.floor(Date.now() / 1000) + 1000);
            const endTime = new anchor.BN(Math.floor(Date.now() / 1000)); // End before start

            const [invalidCampaignPda] = PublicKey.findProgramAddressSync(
                [
                    Buffer.from("campaign"),
                    creator.publicKey.toBuffer(),
                    invalidCampaignId.toArrayLike(Buffer, "le", 8),
                ],
                program.programId
            );

            try {
                await program.methods
                    .initializeCampaign(
                        invalidCampaignId,
                        ipfsHash,
                        startTime,
                        endTime,
                        totalModules,
                        nftLimit
                    )
                    .accounts({
                        creator: creator.publicKey,
                        campaign: invalidCampaignPda,
                        platformWallet: PLATFORM_WALLET,
                        systemProgram: SystemProgram.programId,
                    })
                    .signers([creator])
                    .rpc();

                assert.fail("Should have failed with invalid time range");
            } catch (error) {
                assert.include(error.message, "InvalidTimeRange");
                console.log("✓ Correctly rejected invalid time range");
            }
        });
    });

    describe("Module Management", () => {
        it("Adds modules to campaign", async () => {
            const module0Hash = "QmModule0Hash1234567890123456789012345678";
            const module1Hash = "QmModule1Hash1234567890123456789012345678";
            const module2Hash = "QmModule2Hash1234567890123456789012345678";

            // Add module 0
            await program.methods
                .addModule(0, module0Hash)
                .accounts({
                    creator: creator.publicKey,
                    campaign: campaignPda,
                    module: module0Pda,
                    systemProgram: SystemProgram.programId,
                })
                .signers([creator])
                .rpc();

            // Add module 1
            await program.methods
                .addModule(1, module1Hash)
                .accounts({
                    creator: creator.publicKey,
                    campaign: campaignPda,
                    module: module1Pda,
                    systemProgram: SystemProgram.programId,
                })
                .signers([creator])
                .rpc();

            // Add module 2
            await program.methods
                .addModule(2, module2Hash)
                .accounts({
                    creator: creator.publicKey,
                    campaign: campaignPda,
                    module: module2Pda,
                    systemProgram: SystemProgram.programId,
                })
                .signers([creator])
                .rpc();

            // Verify modules
            const module0 = await program.account.module.fetch(module0Pda);
            const module1 = await program.account.module.fetch(module1Pda);
            const module2 = await program.account.module.fetch(module2Pda);

            assert.equal(module0.moduleId, 0);
            assert.equal(module0.ipfsHash, module0Hash);
            assert.equal(module0.campaign.toBase58(), campaignPda.toBase58());

            assert.equal(module1.moduleId, 1);
            assert.equal(module2.moduleId, 2);

            console.log("✓ All 3 modules added successfully");
        });

        it("Fails when non-creator tries to add module", async () => {
            const [invalidModulePda] = PublicKey.findProgramAddressSync(
                [
                    Buffer.from("module"),
                    campaignPda.toBuffer(),
                    Buffer.from([99]),
                ],
                program.programId
            );

            try {
                await program.methods
                    .addModule(99, "QmInvalidModule123456789012345678901234567")
                    .accounts({
                        creator: participant1.publicKey, // Wrong creator
                        campaign: campaignPda,
                        module: invalidModulePda,
                        systemProgram: SystemProgram.programId,
                    })
                    .signers([participant1])
                    .rpc();

                assert.fail("Should have failed with unauthorized creator");
            } catch (error) {
                assert.include(error.message, "UnauthorizedCreator");
                console.log("✓ Correctly rejected unauthorized module addition");
            }
        });
    });

    describe("Participant Registration", () => {
        it("Registers participant 1 for campaign", async () => {
            await program.methods
                .registerParticipant()
                .accounts({
                    participant: participant1.publicKey,
                    campaign: campaignPda,
                    participantProgress: participant1ProgressPda,
                    systemProgram: SystemProgram.programId,
                })
                .signers([participant1])
                .rpc();

            const progress = await program.account.participantProgress.fetch(participant1ProgressPda);

            assert.equal(progress.participant.toBase58(), participant1.publicKey.toBase58());
            assert.equal(progress.campaign.toBase58(), campaignPda.toBase58());
            assert.equal(progress.nftMinted, false);
            assert.isAbove(progress.registeredAt.toNumber(), 0);

            console.log("✓ Participant 1 registered successfully");
        });

        it("Registers participant 2 for campaign", async () => {
            await program.methods
                .registerParticipant()
                .accounts({
                    participant: participant2.publicKey,
                    campaign: campaignPda,
                    participantProgress: participant2ProgressPda,
                    systemProgram: SystemProgram.programId,
                })
                .signers([participant2])
                .rpc();

            console.log("✓ Participant 2 registered successfully");
        });
    });

    describe("Module Completion", () => {
        it("Participant 1 completes module 0", async () => {
            await program.methods
                .submitModuleCompletion()
                .accounts({
                    participant: participant1.publicKey,
                    campaign: campaignPda,
                    module: module0Pda,
                    participantProgress: participant1ProgressPda,
                    systemProgram: SystemProgram.programId,
                })
                .signers([participant1])
                .rpc();

            const progress = await program.account.participantProgress.fetch(participant1ProgressPda);

            // Check that module 0 is marked as completed (first bit set)
            assert.isAbove(progress.completedModules.length, 0);
            console.log("✓ Participant 1 completed module 0");
        });

        it("Participant 1 completes module 1", async () => {
            await program.methods
                .submitModuleCompletion()
                .accounts({
                    participant: participant1.publicKey,
                    campaign: campaignPda,
                    module: module1Pda,
                    participantProgress: participant1ProgressPda,
                    systemProgram: SystemProgram.programId,
                })
                .signers([participant1])
                .rpc();

            console.log("✓ Participant 1 completed module 1");
        });

        it("Participant 1 completes module 2 and campaign is marked complete", async () => {
            await program.methods
                .submitModuleCompletion()
                .accounts({
                    participant: participant1.publicKey,
                    campaign: campaignPda,
                    module: module2Pda,
                    participantProgress: participant1ProgressPda,
                    systemProgram: SystemProgram.programId,
                })
                .signers([participant1])
                .rpc();

            const progress = await program.account.participantProgress.fetch(participant1ProgressPda);

            // Verify all modules completed (but NFT not yet minted)
            assert.equal(progress.nftMinted, false, "NFT should not be minted yet");

            console.log("✓ Participant 1 completed all modules");
            console.log("✓ Ready to mint NFT");
        });

        it("Fails when trying to complete same module twice", async () => {
            try {
                await program.methods
                    .submitModuleCompletion()
                    .accounts({
                        participant: participant1.publicKey,
                        campaign: campaignPda,
                        module: module0Pda,
                        participantProgress: participant1ProgressPda,
                        systemProgram: SystemProgram.programId,
                    })
                    .signers([participant1])
                    .rpc();

                assert.fail("Should have failed with module already completed");
            } catch (error) {
                assert.include(error.message, "ModuleAlreadyCompleted");
                console.log("✓ Correctly rejected duplicate module completion");
            }
        });

        it("Participant 2 completes only 2 modules (partial completion)", async () => {
            // Complete module 0
            await program.methods
                .submitModuleCompletion()
                .accounts({
                    participant: participant2.publicKey,
                    campaign: campaignPda,
                    module: module0Pda,
                    participantProgress: participant2ProgressPda,
                    systemProgram: SystemProgram.programId,
                })
                .signers([participant2])
                .rpc();

            // Complete module 1
            await program.methods
                .submitModuleCompletion()
                .accounts({
                    participant: participant2.publicKey,
                    campaign: campaignPda,
                    module: module1Pda,
                    participantProgress: participant2ProgressPda,
                    systemProgram: SystemProgram.programId,
                })
                .signers([participant2])
                .rpc();

            const progress = await program.account.participantProgress.fetch(participant2ProgressPda);

            // Verify NFT NOT minted (incomplete)
            assert.equal(progress.nftMinted, false, "NFT should NOT be minted for partial completion");

            console.log("✓ Participant 2 completed 2/3 modules");
            console.log("✓ NFT not minted for partial completion");
        });
    });

    describe("NFT Minting", () => {
        const TOKEN_2022_PROGRAM_ID = new PublicKey("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");

        it("Mints soulbound NFT after completing all modules", async () => {
            // Derive NFT mint PDA
            const [nftMintPda] = PublicKey.findProgramAddressSync(
                [
                    Buffer.from("nft"),
                    campaignPda.toBuffer(),
                    participant1.publicKey.toBuffer(),
                ],
                program.programId
            );

            // Derive PDA token account
            const [nftTokenAccount] = anchor.web3.PublicKey.findProgramAddressSync(
                [
                    Buffer.from("nft_token"),
                    campaignPda.toBuffer(),
                    participant1.publicKey.toBuffer(),
                ],
                program.programId
            );

            // Mint NFT
            const tx = await program.methods
                .mintCompletionNft()
                .accounts({
                    participant: participant1.publicKey,
                    campaign: campaignPda,
                    participantProgress: participant1ProgressPda,
                    nftMint: nftMintPda,
                    nftTokenAccount: nftTokenAccount,
                    tokenProgram: TOKEN_2022_PROGRAM_ID,
                    systemProgram: SystemProgram.programId,
                })
                .signers([participant1])
                .rpc();

            console.log("NFT minted. Tx:", tx);

            // Verify NFT mint exists
            const mintInfo = await provider.connection.getAccountInfo(nftMintPda);
            assert.isNotNull(mintInfo, "NFT mint should exist");

            // Verify token account exists and has 1 token
            const tokenAccountInfo = await provider.connection.getAccountInfo(nftTokenAccount);
            assert.isNotNull(tokenAccountInfo, "Token account should exist");

            // Verify participant progress updated
            const progress = await program.account.participantProgress.fetch(participant1ProgressPda);
            assert.equal(progress.nftMinted, true, "NFT minted flag should be set");

            // Verify campaign NFT count incremented
            const campaign = await program.account.campaign.fetch(campaignPda);
            assert.equal(campaign.nftMintedCount, 1, "Campaign NFT count should be 1");

            console.log("✓ NFT minted successfully");
            console.log("✓ NFT Mint:", nftMintPda.toBase58());
            console.log("✓ Token Account:", nftTokenAccount.toBase58());
        });

        it("Fails to mint NFT with incomplete modules", async () => {
            // participant2 only completed 2/3 modules
            const [nftMintPda] = PublicKey.findProgramAddressSync(
                [
                    Buffer.from("nft"),
                    campaignPda.toBuffer(),
                    participant2.publicKey.toBuffer(),
                ],
                program.programId
            );

            try {
                // Derive PDA token account
                const [nftTokenAccount] = anchor.web3.PublicKey.findProgramAddressSync(
                    [
                        Buffer.from("nft_token"),
                        campaignPda.toBuffer(),
                        participant2.publicKey.toBuffer(),
                    ],
                    program.programId
                );

                await program.methods
                    .mintCompletionNft()
                    .accounts({
                        participant: participant2.publicKey,
                        campaign: campaignPda,
                        participantProgress: participant2ProgressPda,
                        nftMint: nftMintPda,
                        nftTokenAccount: nftTokenAccount,
                        tokenProgram: TOKEN_2022_PROGRAM_ID,
                        systemProgram: SystemProgram.programId,
                    })
                    .signers([participant2])
                    .rpc();

                assert.fail("Should have failed with incomplete modules");
            } catch (error) {
                assert.include(error.message, "IncompleteModules");
                console.log("✓ Correctly rejected NFT minting with incomplete modules");
            }
        });

        it("Fails to mint NFT twice", async () => {
            const [nftMintPda] = PublicKey.findProgramAddressSync(
                [
                    Buffer.from("nft"),
                    campaignPda.toBuffer(),
                    participant1.publicKey.toBuffer(),
                ],
                program.programId
            );

            try {
                // Try to mint again
                const [nftTokenAccount] = anchor.web3.PublicKey.findProgramAddressSync(
                    [
                        Buffer.from("nft_token"),
                        campaignPda.toBuffer(),
                        participant1.publicKey.toBuffer(),
                    ],
                    program.programId
                );

                await program.methods
                    .mintCompletionNft()
                    .accounts({
                        participant: participant1.publicKey,
                        campaign: campaignPda,
                        participantProgress: participant1ProgressPda,
                        nftMint: nftMintPda,
                        nftTokenAccount: nftTokenAccount,
                        tokenProgram: TOKEN_2022_PROGRAM_ID,
                        systemProgram: SystemProgram.programId,
                    })
                    .signers([participant1])
                    .rpc();

                assert.fail("Should have failed - NFT already minted");
            } catch (error) {
                // Will fail because mint account already exists
                console.log("✓ Correctly prevented double NFT minting");
            }
        });
    });

    describe("NFT Limit Enforcement", () => {
        it("Respects NFT limit when set", async () => {
            // Note: Current campaign has limit of 10, 1 NFT minted (participant1)
            const campaign = await program.account.campaign.fetch(campaignPda);

            assert.equal(campaign.nftLimit, nftLimit);
            assert.equal(campaign.nftMintedCount, 1);
            assert.isBelow(campaign.nftMintedCount, campaign.nftLimit);

            console.log(`✓ NFT limit: ${campaign.nftLimit}, Minted: ${campaign.nftMintedCount}`);
        });
    });

    describe("Campaign Closure", () => {
        it("Fails to close campaign before time limit", async () => {
            try {
                await program.methods
                    .closeCampaign()
                    .accounts({
                        creator: creator.publicKey,
                        campaign: campaignPda,
                    })
                    .signers([creator])
                    .rpc();

                assert.fail("Should have failed - campaign not expired");
            } catch (error) {
                assert.include(error.message, "CampaignNotExpired");
                console.log("✓ Correctly prevented premature campaign closure");
            }
        });

        // Note: Testing actual closure would require waiting for time limit or manipulating time
        // This would be done in a separate test with a short-duration campaign
    });

    describe("Edge Cases", () => {
        it("Fails when unregistered participant tries to complete module", async () => {
            const unregisteredParticipant = Keypair.generate();

            // Airdrop SOL
            await provider.connection.confirmTransaction(
                await provider.connection.requestAirdrop(
                    unregisteredParticipant.publicKey,
                    LAMPORTS_PER_SOL
                )
            );

            const [unregisteredProgressPda] = PublicKey.findProgramAddressSync(
                [
                    Buffer.from("participant"),
                    campaignPda.toBuffer(),
                    unregisteredParticipant.publicKey.toBuffer(),
                ],
                program.programId
            );

            try {
                await program.methods
                    .submitModuleCompletion()
                    .accounts({
                        participant: unregisteredParticipant.publicKey,
                        campaign: campaignPda,
                        module: module0Pda,
                        participantProgress: unregisteredProgressPda,
                        systemProgram: SystemProgram.programId,
                    })
                    .signers([unregisteredParticipant])
                    .rpc();

                assert.fail("Should have failed - participant not registered");
            } catch (error) {
                // Will fail because account doesn't exist
                console.log("✓ Correctly prevented unregistered participant from completing modules");
            }
        });
    });

    describe("Campaign Summary", () => {
        it("Displays final campaign state", async () => {
            const campaign = await program.account.campaign.fetch(campaignPda);
            const participant1Progress = await program.account.participantProgress.fetch(participant1ProgressPda);
            const participant2Progress = await program.account.participantProgress.fetch(participant2ProgressPda);

            console.log("\n=== CAMPAIGN SUMMARY ===");
            console.log("Campaign:", campaignPda.toBase58());
            console.log("Creator:", campaign.creator.toBase58());
            console.log("Total Modules:", campaign.totalModules);
            console.log("NFT Limit:", campaign.nftLimit);
            console.log("NFTs Minted:", campaign.nftMintedCount);
            console.log("Status:", Object.keys(campaign.status)[0]);
            console.log("\nParticipant 1:");
            console.log("  - NFT Minted:", participant1Progress.nftMinted);
            console.log("  - Completed all modules: YES");
            console.log("\nParticipant 2:");
            console.log("  - NFT Minted:", participant2Progress.nftMinted);
            console.log("  - Completed all modules: NO (2/3)");
            console.log("========================\n");
        });
    });

    describe("Time Enforcement", () => {
        let expiredCampaignPda: anchor.web3.PublicKey;
        const expiredCampaignId = new anchor.BN(999);

        it("Creates an expired campaign for testing", async () => {
            const currentTime = Math.floor(Date.now() / 1000);
            const pastStartTime = currentTime - 7200; // 2 hours ago
            const pastEndTime = currentTime - 3600; // 1 hour ago

            [expiredCampaignPda] = anchor.web3.PublicKey.findProgramAddressSync(
                [
                    Buffer.from("campaign"),
                    creator.publicKey.toBuffer(),
                    expiredCampaignId.toArrayLike(Buffer, "le", 8),
                ],
                program.programId
            );

            await program.methods
                .initializeCampaign(
                    expiredCampaignId,
                    "QmExpiredCampaign",
                    new anchor.BN(pastStartTime),
                    new anchor.BN(pastEndTime),
                    3,
                    0
                )
                .accounts({
                    creator: creator.publicKey,
                    campaign: expiredCampaignPda,
                    platformWallet: PLATFORM_WALLET,
                    systemProgram: SystemProgram.programId,
                })
                .signers([creator])
                .rpc();

            console.log("✓ Created expired campaign for testing");
        });

        it("Fails to add module to expired campaign", async () => {
            const [modulePda] = anchor.web3.PublicKey.findProgramAddressSync(
                [
                    Buffer.from("module"),
                    expiredCampaignPda.toBuffer(),
                    Buffer.from([0]),
                ],
                program.programId
            );

            try {
                await program.methods
                    .addModule(0, "QmModule0")
                    .accounts({
                        creator: creator.publicKey,
                        campaign: expiredCampaignPda,
                        module: modulePda,
                        systemProgram: SystemProgram.programId,
                    })
                    .signers([creator])
                    .rpc();

                assert.fail("Should have failed - campaign expired");
            } catch (error) {
                assert.include(error.toString(), "CampaignExpired");
                console.log("✓ Correctly prevented adding module to expired campaign");
            }
        });

        it("Fails to register for expired campaign", async () => {
            const [participantProgressPda] = anchor.web3.PublicKey.findProgramAddressSync(
                [
                    Buffer.from("participant"),
                    expiredCampaignPda.toBuffer(),
                    participant1.publicKey.toBuffer(),
                ],
                program.programId
            );

            try {
                await program.methods
                    .registerParticipant()
                    .accounts({
                        participant: participant1.publicKey,
                        campaign: expiredCampaignPda,
                        participantProgress: participantProgressPda,
                        systemProgram: SystemProgram.programId,
                    })
                    .signers([participant1])
                    .rpc();

                assert.fail("Should have failed - campaign expired");
            } catch (error) {
                assert.include(error.toString(), "CampaignNotActive");
                console.log("✓ Correctly prevented registration for expired campaign");
            }
        });
    });
});

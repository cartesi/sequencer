# Epoch lifecycle

What the sling node does with each epoch, from its inputs to its settlement,
and during the epoch's dispute. The consensus contract the node follows
(`InputBox`, `DaveConsensus`, `DaveAppFactory`) is documented in
cartesi/rollups-contracts: its mechanism in the NatSpec of `IDaveConsensus`
and `IApplication`, and what settlement rests on in `docs/dave-consensus.md`.
The tournament protocol the node disputes in is documented in cartesi/dave,
`docs/dispute-game.md`.
Commitment construction is specified in
[`computation-hash.md`](computation-hash.md).

## Epoch states, from the node's perspective

The consensus contract takes each epoch through four states, open, sealed,
staged and settled; the node depends on those states and their entry points
(cartesi/rollups-contracts, the NatSpec of `IDaveConsensus`). The node adds
a fifth:

5. Locally complete: settlement and every remaining bond payment owed to this
   node are resolved in finalized state. Only then does its durable completion
   cursor advance to the next epoch. Other participants may already be working
   on that epoch while this node finishes its refunds.

The node reads each sealed epoch's number, input index upper bound and root
tournament from the consensus contract's `EpochSealed` log. It also depends
on the contract sealing at most 2^24 pending inputs into one epoch, so that
the node splits pending inputs where the contract will
(cartesi/rollups-contracts, `docs/dave-consensus.md`, Epochs).
This node requires a capped consensus. Earlier uncapped deployments are
unsupported: the node stalls at the first seal past the span.
The reader also splits full pending epochs at this boundary before their
seals arrive, so eager execution cannot assign an unrepresentable input
index to the open epoch. A seal must carry the next epoch number, and one
that seals the epoch the reader is numbering must end where its inputs end;
a disagreement fails ingestion before anything is stored, and its error
names the causes it can have (logs missing from the provider, or a consensus
with another cap). A seal over an eagerly split epoch matches that split by
construction, since the consensus seals contiguous epochs at the node's own
cap, so the reader does not compare them. The runner waits for a seal before
rolling to the next epoch, and rolls only if the seal's bounds cover exactly
the epoch's stored inputs, which keeps any mismatch loud before the node
joins the epoch's dispute.

## Consensus layer: staging, sentries and foreclosure

The consensus contract gates staging, sentry claims, acceptance and sentry
rotation on the application not being foreclosed; the node depends on that
gate (cartesi/rollups-contracts, `docs/dave-consensus.md`, Under
foreclosure).

Foreclosure never gates the node's dispute moves, cleanup or bond recovery.
The node reads foreclosure at the Hero's head on a dispute tick that has a
claim, staging or acceptance to send, and sends none while it is set. A reorg
can restore settlement. When recovery is complete and foreclosure is also
finalized, the node exits 30: complete recovery already means the dispute
tree finished at a finalized head. A restart resumes defense and recovery,
or exits on its first tick once nothing remains owed. Foreclosure is not
settlement, so the epoch completion cursor does not advance. A foreclosure
racing read and inclusion can still cost one transaction's gas.

Between epochs the node may join the next root and wait out its allowance
before it exits: an open commitment can still be paired by a late joiner.
A fresh data directory replays history first. An eliminated commitment in an
abandoned root can remain waiting indefinitely.

A terminal application (halted, out of cycle budget, or yielded with an
exception, on any input) ends its epoch in a state the consensus contract can
never stage, by the machine validity rules (cartesi/rollups-contracts,
`docs/dave-consensus.md`, An epoch that cannot be staged). The node still
defends that true state in the root tournament: an undefended root would let
a fabricated, stageable claim win by timeout. Having won, the node holds the epoch with an
error log, like a no-winner result, and foreclosure is how the application
moves on. The runner pages after committing the halting input's batch, so the
guardian need not wait for the root allowance before hearing about the halt.
An open batch waits for the snapshot gap or the seal before it can commit. A
template already terminal is refused at startup instead: the engine starts
every epoch from a state awaiting input, so the node cannot defend such an
application at all, and its epochs are the guardian's alone.

The consensus contract stages a result only if its final state is a manual
`RX_ACCEPTED` yield, by the same machine validity rules. Execution reads the
manual yield's reason directly from HTIF, without loading its guest-sized
payload. Cross-client agreement on these rules requires coordination with the
reference-node team. Capped epoch rollover also requires clients to select
inputs by the sealed index bounds, including inputs carried from earlier
blocks.

Settlement moves no tournament bond (cartesi/rollups-contracts,
`docs/dave-consensus.md`, What settlement rests on). The node explicitly
recovers its winning bonds from the root and linked inner tournaments. Its local epoch lifecycle includes those refunds; the contract's
settlement lifecycle remains independent. A foreign claimant's payment and a
no-winner tournament's retained balance do not prevent local completion.

## Node data flow

Three worker threads share one SQLite database (see
[`node-architecture.md`](node-architecture.md) for the concurrency model):

```
                 finalized input/epoch logs
  Ethereum  ---------------------------------->  blockchain-reader
     ^                                                  |
     | consecutive-nonce batch                          | inputs, epochs
     |                                                  v
  epoch-manager  <-------- settlement data ---------  SQLite
     |                                                  ^
     +-- Hero <--- tournament logs + pinned views --- Ethereum
     |       \--- quartet queries ------------------> SQLite
     |
     +-- settlement + recoveries + completion cursor

  machine-runner  ---- snapshots, window-root quartets -------> SQLite
```

- blockchain-reader (`sling/node/src/blockchain_reader`): polls
  finalized blocks only, reads `InputAdded` and `EpochSealed` logs (none when
  the chain's input count and sealed epoch at the finalized head show nothing
  new), assigns each input to an epoch by comparing its global index against
  sealed boundaries, and writes both tables transactionally together with the
  last-processed block number.
- machine-runner (`sling/node/src/machine_runner`): executes complete
  `--snapshot-gap-inputs` batches while an epoch is open, leaving a shorter
  tail unexecuted. Once the epoch is sealed, it executes the remaining tail
  before rolling. Each input produces one level-0 window-subtree root from its
  stride leaves; accepted inputs advance state, while rejected inputs restore
  the batch's current pre-input checkpoint. The batch publishes only its final
  machine boundary and commits it together with all window roots. Rolling
  stores the settlement info (computation hash, post-epoch machine state hash,
  and the three machine leaf proofs for `iflags_Y`, HTIF tohost, and the first
  TX-buffer block) together with the next epoch's initial snapshot. The TX
  block itself is the outputs Merkle root.
- epoch-manager (`sling/node/src/epoch_manager`): follows the durable
  `epoch_completion` cursor rather than the latest sealed epoch. Until that
  epoch settles, its Hero uses the locally computed settlement material to
  choose a dispute action or one cleanup. A sentry claims the state it
  computed from the first tick it has that material, beside the dispute and
  whoever wins it: the claim follows the Hero's request in the batch, every
  tick until it is on chain. A won root permits the settlement steps: stage
  the verified result, or accept it after agreement or the staging period.
  These calls target only the cursor's epoch. Every available refund joins
  the same batch, even while the root is running. Settled historical epochs
  need no Hero or local execution before the manager can finish their refund
  obligations and advance. A data directory seeded from the state its current
  sealed epoch k starts from (node README) starts the cursor at k and never
  touches an earlier epoch: bonds its signer holds there are the operator's
  to recover.

Recovery starts from the ingested epoch root and follows that tournament's
`NewInnerTournament` descendants. It reads their bond dispositions at one
finalized hash: our recoverable bonds produce calls; recovered, foreign, and
no-winner dispositions need no further payment; running or unknown dispositions
prevent completion. Latest only suppresses already-mined payments. The walked
tree is a finalized fact, so the manager keeps it in memory: each tick walks
only newly finalized blocks, and a tournament leaves the tree once it no longer
owes us a payment, since it has then finished and creates no more children.
The scan runs before the tick's wave is sent, so it must not grow with the
dispute's age or with the tournaments an adversary has created and resolved.
Restart resumes the durable cursor and walks the tree once. "Our" is the
configured signer: after a key change, the previous signer's bonds stay
recoverable by anyone, since `tryRecoveringBond` pays the recorded claimer.

The lane rebuilds each batch from current observations and assigns consecutive
nonces from the signer's latest mined count, with fresh market fees. The node
accepts ordinary races, retries, and modest participation delay while finishing
the previous epoch. The signer's funding floor is in the
[node README](../README.md); the lane's rules are in
[node architecture](node-architecture.md#mutation-scheduling-and-transaction-submission).

Completion releases the old Hero before advancing the cursor. The machine
runner then collects older snapshots and dispute rows during its next plan,
even when idle. It collects only epochs below both the completion cursor and
its newest machine epoch. An incompatible schema needs a fresh data directory
under the node's rebuild policy.

Sentry-claim and settlement calldata are semantic commitments, so their
contents come from finalized inputs and stored settlement data. Latest may
only suppress a call that is already done or no longer needed. This is stricter
than permissionless cleanup: an inapplicable cleanup reverts and any cleanup
that still succeeds is a valid transition, while a stale vote or staged result
could succeed and cannot be repaired by a later retry.

## The dispute loop (Hero)

`sling/node/src/hero`. Once per polling iteration (a tick):

1. Advance one finalized, event-derived recursive `Dispute`, then clone and
   extend it over the disposable latest tail. Events supply
   tournaments, commitments, matches, child links, and match-elimination
   schedules. The tournament reader fetches these logs directly from the
   chain, while the narrow observer reads only the pinned standing and live
   match projections the Hero needs; the node does not fetch every clock or
   every match.
2. React recursively from the root tournament:
   - Build (or load from the main database's quartet cache) the commitment for
     this tournament's level.
   - Not joined yet: use latest only to suppress an already-mined or no-longer
     possible join, then derive the commitment root and last-leaf proof from
     the finalized Solid dispute.
   - In a match at height > 1: bisect (`advanceMatch`) toward the first
     divergent leaf.
   - At height 1: seal (leaf match or inner match). Sealing a non-leaf
     match spawns a child tournament one level deeper; recurse into it.
   - Sealed leaf match: compute the transition proof for the divergent
     meta-cycle (`Ruler::prove_transition`, `engine/ruler.rs`) and call
     `winLeafMatch`.
   - Opponent out of time: win by timeout.
3. When the Hero waits and the root is still running (not when it acts or
   reports a terminal result, such as a lost child), propose at most one
   garbage-collection intent (`hero/gc_planner.rs`). Match cleanup
   compares event schedules with the sampled latest block number; child
   cleanup consumes the tournament standing overlay. A subtree's cleanup goes
   before its parent's own, since a deep deletion starts the windows its
   ancestors wait on, and a cleanup is selected only when that tick has no
   Hero response. Cleanup plans eliminations only: the node never propagates
   a Sybil-versus-Sybil child's winner, which may linger until its carryover
   window ends; that window is defined in cartesi/dave,
   `docs/dispute-game.md`. It delays settlement, not the correct commitment's
   survival.
4. A won inner tournament propagates to the parent match; losing the root
   tournament is reported (and should page a human: it means our
   commitment is wrong or we were censored beyond the protocol's bound).

The reader retains one in-memory Solid dispute between iterations and persists
none of it; on restart, after a finalized event fails to fold onto it, or after
a phase read on the Hero's path contradicts it, the node refolds Solid from the
chain, starting at the root tournament's creation block. Latest Foam never
survives a tick. The main quartet cache (`sling_nodes`) and machine snapshots
remain the computation cache.

The node follows tournaments only from the root that `EpochSealed` names,
through each parent's `NewInnerTournament`, and never reads the factories'
events. It joins only a tournament whose creation the finalized prefix holds,
since a reorg can put an orphan clone at an address read from latest.

## Settlement invariant

Staging is planned only after the local Hero reports the root won. It then
asserts that the winner's commitment and final state equal the locally
computed ones, and acceptance asserts the same of the staged final state and
outputs root; a mismatch there means a node bug or corrupt local state, so it
panics (node-architecture.md, failure policy). Every settlement read is
pinned to the latest block where the Hero observed its win. The node depends
on the contract deriving the stageable winner from the same standing the Hero
reads (cartesi/rollups-contracts, `docs/dave-consensus.md`, What settlement
rests on), so both sides
describe one block and a tip reorg cannot fire an assert. A lost root or
a root without a winner is an error log every tick and is never staged; a
lost root should page a human. Its error says whether the winner ends in this
node's final state (this node was not defended in time; the correct state
settles once someone stages and accepts it, unless the epoch ended terminal,
which nobody can stage) or another (a divergence: the guardian can still
foreclose during the claim staging period). Either way a sentry's claim of
its own state, made beside the dispute or at the latest now, is the dissent
the guardian reads; once a divergent state settles, the node stops with exit
30 when its next epoch starts from it. A won root whose final state does not
settle is held with an error (the terminal case above).

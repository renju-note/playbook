//! What quintet proves: that the winner has a mate, and which replies the
//! winner's threat already answers.

use crate::rules;
use quintet::board::{Board, Player, Point};
use quintet::mate::{
    AUTO_LIMIT, DFPNSVCTSolver, DFSSolver, NodeBudget, ProofTree, Solver, VCFState, VCTState,
};

const VCF_LIMIT: u8 = 30;
const VCF_NODES: u64 = 100_000;
const VCT_NODES: u64 = 20_000_000;
/// The nested VCF depths a threat is looked for under, the cheapest first,
/// and its nodes at each.
const THREAT_LIMITS: [u8; 3] = [2, 3, 1];
const THREAT_NODES: u64 = 1_000_000;
/// Nodes to check that the threat survives one reply.
const REPLY_NODES: u64 = 300_000;

pub struct Prover {
    winner: Player,
    vcf: DFSSolver,
    vct: DFPNSVCTSolver,
}

impl Prover {
    pub fn new(winner: Player) -> Self {
        Self {
            winner,
            vcf: DFSSolver::new(),
            vct: DFPNSVCTSolver::new(),
        }
    }

    /// Whether the winner, to move, has a mate by fours or threats. It may
    /// start by blocking the loser's four.
    pub fn has_mate(&mut self, board: &Board) -> bool {
        if !rules::four_eyes(board, self.winner).is_empty() {
            return true;
        }
        let state = &mut VCFState::from_board(board, self.winner, VCF_LIMIT);
        let budget = &mut NodeBudget::new(VCF_NODES);
        if self.vcf.solve(state, budget).is_proven() {
            return true;
        }
        if self.has_vct(board) {
            return true;
        }
        // What the solver remembers of other positions can lead it astray:
        // a mate it runs out of nodes for may be a short search afresh.
        self.vct = DFPNSVCTSolver::new();
        self.has_vct(board)
    }

    fn has_vct(&mut self, board: &Board) -> bool {
        let budget = &mut NodeBudget::new(VCT_NODES);
        let mate = self.vct.solve_auto(board, self.winner, budget);
        mate.is_proven()
    }

    /// The replies on `board`, the loser to move, that need an answer: `None`
    /// if the loser wins at once. With `all`, also those that the winner's
    /// threat answers.
    pub fn replies(&mut self, board: &Board, all: bool) -> Option<Vec<Point>> {
        let loser = self.winner.opponent();
        if rules::winner(board) == Some(self.winner) {
            return Some(vec![]);
        }
        if !rules::four_eyes(board, loser).is_empty() {
            return None;
        }
        match rules::four_eyes(board, self.winner)[..] {
            [] => {}
            [eye] if rules::is_legal(board, loser, eye) => return Some(vec![eye]),
            _ => return Some(vec![]),
        }
        let mut open = rules::legal_moves(board, loser);
        if let Some((tree, limit)) = (!all).then(|| self.threat(board)).flatten() {
            open.retain(|&p| tree.zone().contains(p) && !self.stands(board, p, &tree, limit));
        }
        Some(open)
    }

    /// The winner's mate should the loser pass.
    fn threat(&mut self, board: &Board) -> Option<(ProofTree, u8)> {
        for limit in THREAT_LIMITS {
            let state = &mut VCTState::from_board(board, self.winner, AUTO_LIMIT, limit);
            let budget = &mut NodeBudget::new(THREAT_NODES);
            if !self.vct.solve(state, budget).is_proven() {
                continue;
            }
            let budget = &mut NodeBudget::new(THREAT_NODES);
            if let Some(tree) = self.vct.proof_tree(state, budget) {
                return Some((tree, limit));
            }
        }
        None
    }

    /// Whether the threat's proof holds after `reply`.
    fn stands(&mut self, board: &Board, reply: Point, tree: &ProofTree, limit: u8) -> bool {
        let next = board.with_stone(self.winner.opponent(), reply);
        if rules::winner(&next).is_some() {
            return false;
        }
        let state = &mut VCTState::from_board(&next, self.winner, AUTO_LIMIT, limit);
        let budget = &mut NodeBudget::new(REPLY_NODES);
        self.vct.proves(state, tree, budget)
    }
}

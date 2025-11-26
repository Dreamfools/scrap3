use crate::combat_scene::ui::BoardViewPos;
use crate::combat_scene::world::helpers;
use crate::combat_scene::CombatSceneContext;
use match3::rect_board::GridMoveStrategy;
use math::board::{CellIndex, GridPos};
use ndshape::Shape as _;
use serde::{Deserialize, Serialize};
use std::fmt::Debug;
use tracing::instrument;
use world_utils::checks::HaltResult;

#[derive(Debug, Clone)]
pub enum DragEvent {
    CursorDown(GridPos),
    CursorUp(GridPos),
    Move(GridPos),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InputStage {
    WaitingForInput,
    Movement { pos: GridPos, cursor: BoardViewPos },
    Matching,
    SkyFall,
    Animations,
}

impl InputStage {
    #[allow(clippy::needless_pass_by_value)]
    pub fn handle_drag(
        ctx: &mut CombatSceneContext,
        event: DragEvent,
        cursor: BoardViewPos,
    ) -> HaltResult<()> {
        match ctx.state.stage {
            InputStage::WaitingForInput => {
                if let DragEvent::CursorDown(pos) = event {
                    ctx.state.stage = InputStage::Movement { pos, cursor };
                }
                Ok(())
            }
            InputStage::Movement { pos, .. } => {
                match event {
                    DragEvent::CursorUp(_) => {
                        ctx.state.stage = InputStage::Matching;
                        Ok(())
                    }
                    DragEvent::Move(new_pos) => {
                        let shape = ctx.state.board.shape.clone();
                        let source = shape.linearize([pos.x as usize, pos.y as usize]);
                        let target = shape.linearize([new_pos.x as usize, new_pos.y as usize]);

                        let mut from = source;
                        for to in
                            ctx.state
                                .board
                                .move_gem(source, target, GridMoveStrategy::Diagonals)
                        {
                            helpers::world_gem_move(
                                ctx,
                                ctx.state.board.board[from],
                                CellIndex(from),
                                CellIndex(to),
                                false,
                            )?;
                            helpers::world_gem_move(
                                ctx,
                                ctx.state.board.board[to],
                                CellIndex(to),
                                CellIndex(from),
                                false,
                            )?;

                            // TODO: movement hazards, interruptions, events
                            ctx.state.board.board.swap(from, to);
                            from = to;

                            let [x, y] = shape.delinearize(to);
                            ctx.state.stage = InputStage::Movement {
                                pos: GridPos::new(x as u32, y as u32),
                                cursor,
                            };

                            // TODO: animate movement
                        }

                        Ok(())
                    }
                    _ => Ok(()),
                }
            }
            _ => Ok(()),
        }
    }

    #[instrument(skip_all, level = "error")]
    pub fn update(ctx: &mut CombatSceneContext) -> HaltResult<()> {
        match ctx.state.stage {
            InputStage::WaitingForInput => {
                // Nothing to do
            }
            InputStage::Movement { pos, cursor } => {}
            InputStage::Matching => {
                ctx.state.stage = InputStage::WaitingForInput;
            }
            InputStage::SkyFall => {
                todo!()
            }
            InputStage::Animations => {
                todo!()
            }
        }
        Ok(())
    }
}

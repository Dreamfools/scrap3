use crate::combat_scene::world::components::board_view_position::BoardViewPosition;
use crate::combat_scene::world::components::ui_renderable::BoardRenderable;
use crate::combat_scene::world::stage::{DragEvent, InputStage};
use crate::combat_scene::CombatSceneContext;
use crate::Registry;
use assets::common::textures::sprite::SpriteData;
use assets::common::textures::Sprite;
use inline_tweak::tweak;
use math::board::{CellIndex, GridMath, GridPos, GridSize};
use math::glamour::{point, size2, Point2, Rect, Size2, Unit};
use ndshape::Shape as _;
use tracing::trace;
use world_utils::checks::HaltResult;
use yakui::event::{EventInterest, EventResponse, WidgetEvent};
use yakui::paint::PaintRect;
use yakui::util::widget;
use yakui::widget::{EventContext, LayoutContext, PaintContext, Widget};
use yakui::{Constraints, Response, TextureId};

pub fn board<'a>(ctx: &'a mut CombatSceneContext<'a>) -> Response<HaltResult<()>> {
    widget::<BoardWidget>(ctx)
}

pub struct BoardView;
impl Unit for BoardView {
    type Scalar = f32;
}

pub type BoardViewPos = Point2<BoardView>;
pub type BoardViewSize = Size2<BoardView>;
pub type BoardViewRect = Rect<BoardView>;

#[derive(Debug, Clone)]
pub struct BoardWidget {
    math: GridMath<BoardView>,
    board_size: GridSize,
    draw_calls: Vec<DrawCall>,

    last_cursor_pos: BoardViewPos,
    last_grid_pos: GridPos,
    events: Vec<DragEvent>,
}

#[derive(Debug, Clone)]
struct DrawCall {
    rect: BoardViewRect,
    layer: i32,
    tint: macroquad::color::Color,
    texture: Option<(TextureId, yakui::Rect)>,
}

impl BoardWidget {
    #[allow(clippy::needless_pass_by_value)]
    pub fn draw(&mut self, registry: &Registry, pos: &BoardViewPosition, render: BoardRenderable) {
        let size = Size2 {
            width: render.size.width * self.math.cell_width(),
            height: render.size.height * self.math.cell_height(),
        };
        let rect = Rect {
            origin: pos.0 - (size.to_vector() / 2.0),
            size,
        };
        let call = match render.sprite {
            SpriteData::Sprite { sprite, tint } => DrawCall {
                rect,
                layer: render.z_order.as_i32(),
                tint: tint.0,
                texture: Some((
                    Sprite::from(sprite).yakui_texture(registry),
                    yakui::Rect::ONE,
                )),
            },
            SpriteData::Tilemap { .. } => {
                todo!("Render tilemap sprites in the yakui UI")
            }
            SpriteData::SolidColor { color } => DrawCall {
                rect,
                layer: render.z_order.as_i32(),
                tint: color.0,
                texture: None,
            },
        };

        self.draw_calls.push(call);
    }
}

impl Widget for BoardWidget {
    type Props<'a> = &'a mut CombatSceneContext<'a>;
    type Response = HaltResult<()>;

    fn new() -> Self {
        Self {
            math: GridMath::new(BoardViewRect::ZERO, 1, 1, false),
            board_size: Default::default(),
            draw_calls: vec![],
            last_cursor_pos: Default::default(),
            last_grid_pos: Default::default(),
            events: vec![],
        }
    }

    fn update(&mut self, props: Self::Props<'_>) -> Self::Response {
        let ctx = props;
        let shape = &ctx.state.board.shape;
        let [width, height] = shape.as_array();

        self.draw_calls.clear();

        self.math = GridMath::new(
            BoardViewRect::new(point!(0.0, 0.0), size2!(width as f32, height as f32)),
            width as u32,
            height as u32,
            false,
        );
        self.board_size = self.math.size();

        for (_, (pos, renderable)) in ctx
            .state
            .world
            .query_mut::<(&BoardViewPosition, &BoardRenderable)>()
        {
            self.draw(ctx.registry, pos, renderable.clone());
        }

        self.draw_calls.sort_by_key(|draw| draw.layer);

        for evt in self.events.drain(..) {
            InputStage::handle_drag(ctx, evt, self.last_cursor_pos)?;
        }

        Ok(())
    }

    fn layout(&self, _ctx: LayoutContext<'_>, constraints: Constraints) -> yakui::Vec2 {
        let ar = self.board_size.height as f32 / self.board_size.width as f32;

        let width = constraints.max.x;
        let height = width * ar;

        let constrained_height = constraints.constrain_height(height);
        if constrained_height == height {
            yakui::Vec2::new(width, height)
        } else {
            yakui::Vec2::new(constrained_height / ar, constrained_height)
        }
    }

    fn paint(&self, ctx: PaintContext<'_>) {
        fn view_to_screen(view: BoardViewRect, tile_rect: yakui::Rect) -> yakui::Rect {
            yakui::Rect::from_pos_size(
                yakui::Vec2::from(view.origin.to_array()) * tile_rect.size() + tile_rect.pos(),
                yakui::Vec2::from(view.size.to_array()) * tile_rect.size(),
            )
        }
        #[inline_tweak::tweak_fn]
        fn board_colors() -> (yakui::Color, yakui::Color) {
            (
                yakui::Color::rgb(0x49, 0x2b, 0x1b),
                yakui::Color::rgb(0x36, 0x20, 0x16),
            )
        }

        let layout_node = ctx.layout.get(ctx.dom.current()).unwrap();
        let board_rect = layout_node.rect;
        let mut tile_rect = board_rect.div_vec2(yakui::Vec2::new(
            self.math.width() as f32,
            self.math.height() as f32,
        ));
        tile_rect.set_pos(board_rect.pos());

        // Drawing grid
        let (primary, secondary) = board_colors();

        let mut paint = PaintRect::new(board_rect);
        paint.color = primary;
        paint.add(ctx.paint);

        for y in 0..self.board_size.height {
            for x in 0..self.board_size.width {
                if (x + y) % 2 == 0 {
                    continue;
                }
                let i = x + y * self.board_size.width;
                let rect = self.math.rect_at_index(CellIndex(i as usize));

                let mut paint = PaintRect::new(view_to_screen(rect, tile_rect));
                paint.color = secondary;
                paint.add(ctx.paint);
            }
        }

        // Gems
        for draw in &self.draw_calls {
            let rect = view_to_screen(draw.rect, tile_rect);

            let mut paint = PaintRect::new(rect);
            paint.texture = draw.texture;
            let color = draw.tint.to_vec();
            paint.color = yakui::Color::from_linear(color);
            paint.add(ctx.paint);
        }
    }

    fn event_interest(&self) -> EventInterest {
        EventInterest::MOUSE_ALL
    }

    fn event(&mut self, ctx: EventContext<'_>, event: &WidgetEvent) -> EventResponse {
        fn cursor_pos(
            ctx: &EventContext<'_>,
            math: &GridMath<BoardView>,
            pos: &yakui::Vec2,
        ) -> BoardViewPos {
            let layout_node = ctx.layout.get(ctx.dom.current()).unwrap();
            let board_rect = layout_node.rect;
            let rect_size = board_rect.size();
            let local_pos = (*pos - board_rect.pos()) / rect_size;
            let x = local_pos.x.clamp(0.0, rect_size.x) * math.width() as f32;
            let y = local_pos.y.clamp(0.0, rect_size.y) * math.height() as f32;
            BoardViewPos::new(x, y)
        }

        match event {
            WidgetEvent::MouseButtonChanged {
                down,
                inside,
                position,
                ..
            } => {
                if !inside && *down {
                    return EventResponse::Bubble;
                }
                let pos = cursor_pos(&ctx, &self.math, position);
                let grid_pos = self.math.view_to_grid(pos);
                if *down {
                    self.events.push(DragEvent::CursorDown(grid_pos));
                    trace!("Mouse down at grid position: {:?}", grid_pos);
                } else {
                    self.events.push(DragEvent::CursorUp(grid_pos));
                    trace!("Mouse up at grid position: {:?}", grid_pos);
                }
                return EventResponse::Sink;
            }
            WidgetEvent::MouseMoved(Some(pos)) => {
                let new_pos = cursor_pos(&ctx, &self.math, pos);

                let new_grid = self.math.view_to_grid(new_pos);

                self.last_cursor_pos = new_pos;
                if self.last_grid_pos != new_grid {
                    // allow for diagonal moves by creating a dead zone in the corners
                    let radius = tweak!(0.6f32);
                    let radius2 = radius * radius;
                    let center = self.math.center_at_index(self.math.pos_to_index(new_grid));
                    let d2 = center.distance_squared(self.last_cursor_pos);
                    if d2 <= radius2 {
                        self.events.push(DragEvent::Move(new_grid));
                        self.last_grid_pos = new_grid;
                        trace!("Mouse moved to grid position: {:?}", new_grid);
                    }
                }
            }
            _ => {}
        }

        EventResponse::Bubble
    }
}

use core::fmt::{Debug, Formatter};
use core::hash::{Hash, Hasher};
use glamour::{point, size, Box2, Point2, Rect, Size2, Unit};
use ndshape::{RuntimeShape, Shape as _};
use utils::cmp::max_of;

#[derive(Debug, Copy, Clone, Default)]
pub struct Cell;
impl Unit for Cell {
    type Scalar = u32;
}

pub struct Screen;
impl Unit for Screen {
    type Scalar = f32;
}

pub type GridPos = Point2<Cell>;
pub type GridSize = Size2<Cell>;

pub type ScreenPos = Point2<Screen>;
pub type ScreenRect = Rect<Screen>;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
#[repr(transparent)]
pub struct CellIndex(pub usize);

impl Hash for CellIndex {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}
pub struct GridMath<ViewUnits: Unit<Scalar = f32>> {
    rect: Rect<ViewUnits>,
    shape: RuntimeShape<u32, 2>,
    cols: u32,
    rows: u32,
    cell_width: f32,
    cell_height: f32,
    swap_y: bool,
}

impl<ViewUnits: Unit<Scalar = f32>> Clone for GridMath<ViewUnits> {
    fn clone(&self) -> Self {
        Self {
            rect: self.rect,
            shape: self.shape.clone(),
            cols: self.cols,
            rows: self.rows,
            cell_width: self.cell_width,
            cell_height: self.cell_height,
            swap_y: self.swap_y,
        }
    }
}

impl<ViewUnits: Unit<Scalar = f32>> GridMath<ViewUnits> {
    #[must_use]
    pub fn new(rect: Rect<ViewUnits>, cols: u32, rows: u32, swap_y: bool) -> Self {
        let cell_width = rect.width() / cols as f32;
        let cell_height = rect.height() / rows as f32;
        Self {
            rect,
            shape: RuntimeShape::<u32, 2>::new([cols, rows]),
            cols,
            rows,
            cell_width,
            cell_height,
            swap_y,
        }
    }

    #[inline]
    #[must_use]
    fn linearize(&self, x: u32, y: u32) -> usize {
        if self.swap_y {
            self.shape.linearize([x, self.rows - y - 1]) as usize
        } else {
            self.shape.linearize([x, y]) as usize
        }
    }

    #[inline]
    #[must_use]
    fn delinearize(&self, pos: usize) -> (u32, u32) {
        let [x, mut y] = self.shape.delinearize(pos as u32);
        if self.swap_y {
            y = self.rows - y - 1;
        }

        (x, y)
    }

    #[inline]
    #[must_use]
    pub fn index_to_pos(&self, index: CellIndex) -> GridPos {
        let (x, y) = self.delinearize(index.0);
        GridPos { x, y }
    }

    #[inline]
    #[must_use]
    pub fn pos_to_index(&self, pos: GridPos) -> CellIndex {
        CellIndex(self.linearize(pos.x, pos.y))
    }

    /// Returns the closest position to the given view position, clamped to the grid
    #[inline]
    #[must_use]
    pub fn view_to_grid(&self, pos: Point2<ViewUnits>) -> GridPos {
        let x = ((pos.x - self.rect.origin.x) / self.cell_width) as u32;
        let y = ((pos.y - self.rect.origin.y) / self.cell_height) as u32;
        point!(x.clamp(0, self.cols), y.clamp(0, self.rows))
    }

    /// Returns the closest index to the given view position, clamped to the grid
    #[inline]
    #[must_use]
    pub fn view_to_index(&self, pos: Point2<ViewUnits>) -> CellIndex {
        let grid_pos = self.view_to_grid(pos);
        self.pos_to_index(grid_pos)
    }

    /// Returns a rect for a cell in a grid
    #[inline]
    #[must_use]
    pub fn rect_at_index(&self, index: CellIndex) -> Rect<ViewUnits> {
        let (x, y) = self.delinearize(index.0);
        let minx = self.rect.origin.x + x as f32 * self.cell_width;
        let miny = self.rect.origin.y + y as f32 * self.cell_height;
        let maxx = minx + self.cell_width;
        let maxy = miny + self.cell_height;

        Box2::new(Point2::new(minx, miny), Point2::new(maxx, maxy)).into()
    }

    /// Returns the center of a cell in a grid
    #[inline]
    #[must_use]
    pub fn center_at_index(&self, index: CellIndex) -> Point2<ViewUnits> {
        self.center_at_pos(self.index_to_pos(index))
    }

    /// Returns the center of a cell in a grid
    #[inline]
    #[must_use]
    pub fn center_at_pos(&self, pos: GridPos) -> Point2<ViewUnits> {
        let pos_x = self.rect.origin.x + (pos.x as f32 + 0.5) * self.cell_width;
        let pos_y = self.rect.origin.y + (pos.y as f32 + 0.5) * self.cell_height;
        point!(pos_x, pos_y)
    }

    /// Returns a single cell-sized rect with minx and miny at zero
    #[inline]
    #[must_use]
    pub fn unit_cell(&self) -> Rect<ViewUnits> {
        Rect::from_size(size!(self.cell_width, self.cell_height))
    }

    /// Returns the squared euclidean distance between two cells
    #[inline]
    #[must_use]
    pub fn distance2(&self, a: CellIndex, b: CellIndex) -> f32 {
        let (ax, ay) = self.delinearize(a.0);
        let (bx, by) = self.delinearize(b.0);
        let dx = ax as f32 - bx as f32;
        let dy = ay as f32 - by as f32;
        dx * dx + dy * dy
    }

    /// Returns the euclidean distance between two cells
    #[inline]
    #[must_use]
    pub fn distance(&self, a: CellIndex, b: CellIndex) -> f32 {
        self.distance2(a, b).sqrt()
    }

    /// Returns the grid (manhattan) distance between two cells
    #[inline]
    #[must_use]
    pub fn grid_distance(&self, a: GridPos, b: GridPos) -> usize {
        let dx = (a.x as isize - b.x as isize).abs();
        let dy = (a.y as isize - b.y as isize).abs();
        max_of(dx, dy) as usize
    }

    /// Returns the grid (manhattan) distance between two cells
    #[inline]
    #[must_use]
    pub fn grid_distance_idx(&self, a: CellIndex, b: CellIndex) -> usize {
        let (ax, ay) = self.delinearize(a.0);
        let (bx, by) = self.delinearize(b.0);
        let dx = (ax as isize - bx as isize).abs();
        let dy = (ay as isize - by as isize).abs();
        max_of(dx, dy) as usize
    }

    #[inline]
    #[must_use]
    pub fn cell_width(&self) -> f32 {
        self.cell_width
    }

    #[inline]
    #[must_use]
    pub fn cell_height(&self) -> f32 {
        self.cell_height
    }

    #[inline]
    #[must_use]
    pub fn size(&self) -> GridSize {
        size!(self.cols, self.rows)
    }

    #[inline]
    #[must_use]
    pub fn width(&self) -> u32 {
        self.cols
    }

    #[inline]
    #[must_use]
    pub fn height(&self) -> u32 {
        self.rows
    }

    #[inline]
    #[must_use]
    pub fn shape(&self) -> &RuntimeShape<u32, 2> {
        &self.shape
    }
}

impl<ViewUnits: Unit<Scalar = f32>> Debug for GridMath<ViewUnits> {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("GridMath")
            .field("rect", &self.rect)
            .field("cols", &self.cols)
            .field("rows", &self.rows)
            .field("cell_width", &self.cell_width)
            .field("cell_height", &self.cell_height)
            .finish()
    }
}

use crossterm::{cursor, event, execute, terminal};
use glam::U8Vec2;
use grid::Grid;
use rand::seq::IteratorRandom;
use std::{
    collections::VecDeque,
    io::{self, Write},
    time::{Duration, Instant},
};

const GRID_SIZE: U8Vec2 = U8Vec2::new(16, 16);
const GRID_AREA: u16 = GRID_SIZE.x as u16 * GRID_SIZE.y as u16;

struct State {
    snake: VecDeque<U8Vec2>,
    apple: U8Vec2,
    timer: Instant,

    // DIR is placed at the end to avoid exessive padding.
    // 0 - left; 1 - down; 2 - up; 3 - right; (yes I use vim)
    dir: u8,

    // 0 - keep going, 1 - victory, 2 - loss;
    exit: u8,

    debug_mode: bool,
}
impl State {
    fn init() -> Self {
        let snake = VecDeque::from([U8Vec2::new(GRID_SIZE.x / 2, GRID_SIZE.y / 2)]);
        let apple = (0..GRID_AREA)
            .map(|idx| {
                U8Vec2::new(
                    (idx % GRID_SIZE.x as u16) as u8,
                    (idx / GRID_SIZE.x as u16) as u8,
                )
            })
            .filter(|potential| !snake.contains(potential))
            .choose(&mut rand::rng())
            .unwrap();

        Self {
            snake,
            apple,
            timer: Instant::now(),
            dir: 1,
            exit: 0,
            debug_mode: std::env::args().any(|arg| arg == "--debug" || arg == "-d"),
        }
    }

    fn move_snake(&mut self) {
        let head = self.snake.front().unwrap();

        // Checked movement, with
        let new_head = match self.dir {
            0 if head.x > 0 => Some(U8Vec2::new(head.x - 1, head.y)),
            1 if head.y < GRID_SIZE.y - 1 => Some(U8Vec2::new(head.x, head.y + 1)),
            2 if head.y > 0 => Some(U8Vec2::new(head.x, head.y - 1)),
            3 if head.x < GRID_SIZE.x - 1 => Some(U8Vec2::new(head.x + 1, head.y)),
            _ => None,
        }
        .unwrap_or_else(|| {
            self.exit = 2;
            U8Vec2::default()
        });

        // Don't move if you die
        if self.exit > 0 {
            return;
        }

        // If you ate don't pop back (and spawn a new apple)
        if new_head == self.apple {
            self.spawn_apple();
        } else {
            self.snake.pop_back();
        }

        // Check for collision with body.
        if self.snake.contains(&new_head) {
            self.exit = 2;
        }

        // Push the new head
        self.snake.push_front(new_head);
    }

    fn spawn_apple(&mut self) {
        self.apple = (0..GRID_AREA)
            .map(|idx| {
                U8Vec2::new(
                    (idx % GRID_SIZE.x as u16) as u8,
                    (idx / GRID_SIZE.x as u16) as u8,
                )
            })
            .filter(|potential| !self.snake.contains(potential))
            .choose(&mut rand::rng())
            .unwrap_or_else(|| {
                self.exit = 1;
                U8Vec2::new(0, 0)
            });
    }

    fn render(&self) {
        let mut out = io::stdout().lock();
        execute!(
            out,
            terminal::Clear(terminal::ClearType::All),
            cursor::MoveTo(0, 0)
        )
        .unwrap();

        if self.debug_mode {
            let _ = write!(out, "Head position: {}\n\r", self.snake.front().unwrap());
            let _ = write!(out, "Snake cells: {:?}\n\r", self.snake);
            let _ = write!(out, "Snake length: {}\n\r", self.snake.len());
            let _ = write!(out, "Movement direction: {}\n\n\r", self.dir);
            let _ = write!(out, "Apple position: {}\n\n\r", self.apple);
            let _ = write!(out, "Exit code: {}\n\r", self.exit);
        } else if self.exit == 0 {
            let mut buffer: Grid<&str> =
                Grid::init(GRID_SIZE.x as usize, GRID_SIZE.y as usize, "  ");

            for (idx, position) in self.snake.iter().enumerate() {
                buffer[(position.x as usize, position.y as usize)] = if idx == 0 {
                    match self.dir {
                        0 => " <",
                        1 => " v",
                        2 => " ^",
                        3 => " >",

                        _ => unreachable!(),
                    }
                } else {
                    " 0"
                }
            }

            buffer[(self.apple.x as usize, self.apple.y as usize)] = " X";

            for x in 0..(GRID_SIZE.x + 2) {
                if x == 0 {
                    let _ = write!(out, " +");
                } else if x == GRID_SIZE.x + 1 {
                    let _ = write!(out, "-+\n\r");
                } else {
                    let _ = write!(out, "--");
                }
            }

            for y in 0..(GRID_SIZE.y as usize) {
                let _ = write!(out, " |");

                for x in 0..(GRID_SIZE.x as usize) {
                    let _ = write!(out, "{}", buffer[(x, y)]);
                }

                let _ = write!(out, " |\n\r");
            }

            for x in 0..(GRID_SIZE.x + 2) {
                if x == 0 {
                    let _ = write!(out, " +");
                } else if x == GRID_SIZE.x + 1 {
                    let _ = write!(out, "-+\n\r");
                } else {
                    let _ = write!(out, "--");
                }
            }
        } else if self.exit == 1 {
            let _ = write!(
                out,
                "db    db  .d88b.  db    db      db   d8b   db d888888b d8b   db\n\r"
            );
            let _ = write!(
                out,
                "`8b  d8' .8P  Y8. 88    88      88   I8I   88   `88'   888o  88\n\r"
            );
            let _ = write!(
                out,
                " `8bd8'  88    88 88    88      88   I8I   88    88    88V8o 88\n\r"
            );
            let _ = write!(
                out,
                "   88    88    88 88    88      Y8   I8I   88    88    88 V8o88\n\r"
            );
            let _ = write!(
                out,
                "   88    `8b  d8' 88b  d88      `8b d8'8b d8'   .88.   88  V888\n\r"
            );
            let _ = write!(
                out,
                "   YP     `Y88P'  ~Y8888P'       `8b8' `8d8'  Y888888P VP   V8P\n\r"
            );
        } else if self.exit == 2 {
            let _ = write!(
                out,
                "db    db  .d88b.  db    db      db       .d88b.  .d8888. d88888b\n\r"
            );
            let _ = write!(
                out,
                "`8b  d8' .8P  Y8. 88    88      88      .8P  Y8. 88'  YP 88'    \n\r"
            );
            let _ = write!(
                out,
                " `8bd8'  88    88 88    88      88      88    88 `8bo.   88ooooo\n\r"
            );
            let _ = write!(
                out,
                "   88    88    88 88    88      88      88    88   `Y8b. 88~~~~~\n\r"
            );
            let _ = write!(
                out,
                "   88    `8b  d8' 88b  d88      88booo. `8b  d8' db   8D 88.    \n\r"
            );
            let _ = write!(
                out,
                "   YP     `Y88P'  ~Y8888P'      Y88888P  `Y88P'  `8888Y' Y88888P\n\r"
            );
        }

        let _ = out.flush();
    }
}

fn main() {
    execute!(io::stdout(), terminal::Clear(terminal::ClearType::All)).expect("Couldn't clear terminal.\nThis means that the terminal is probably not crossterm compatible.");
    let _raw = TermModeGuard::new();

    let mut state = State::init();
    while state.exit == 0 {
        if Instant::now().duration_since(state.timer).as_millis() >= get_sleep_duration(&state) {
            state.move_snake();
            state.timer = Instant::now();
        }

        if event::poll(Duration::from_secs(0)).unwrap()
            && let event::Event::Key(key) = event::read().unwrap()
            && key.kind == event::KeyEventKind::Press
        {
            match key.code {
                event::KeyCode::Left | event::KeyCode::Char('h') | event::KeyCode::Char('a') => {
                    state.dir = 0
                }
                event::KeyCode::Down | event::KeyCode::Char('j') | event::KeyCode::Char('s') => {
                    state.dir = 1
                }
                event::KeyCode::Up | event::KeyCode::Char('k') | event::KeyCode::Char('w') => {
                    state.dir = 2
                }
                event::KeyCode::Right | event::KeyCode::Char('l') | event::KeyCode::Char('d') => {
                    state.dir = 3
                }

                event::KeyCode::Char('c')
                    if key.modifiers.contains(event::KeyModifiers::CONTROL) =>
                {
                    state.exit = 127
                }
                event::KeyCode::Esc => state.exit = 127,

                _ => (),
            }
        }

        state.render();
        std::thread::sleep(Duration::from_millis(16));
    }
}

fn get_sleep_duration(state: &State) -> u128 {
    const BASE: f64 = 250.0;
    const MAX: f64 = 500.0;

    (BASE + (MAX - BASE) * (1.0 - (-2.5 * (state.snake.len() as f64 / GRID_AREA as f64)).exp()))
        as u128
}

struct TermModeGuard;
impl TermModeGuard {
    fn new() -> Self {
        terminal::enable_raw_mode().unwrap();
        let _ = execute!(io::stdout(), cursor::Hide);

        Self
    }
}
impl Drop for TermModeGuard {
    fn drop(&mut self) {
        terminal::disable_raw_mode().unwrap();
        let _ = execute!(io::stdout(), cursor::Show);
        println!();
    }
}

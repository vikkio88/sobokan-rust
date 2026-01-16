use ggez::{
    event,
    glam::Vec2,
    graphics::{self, Color},
};

pub struct Game {
    pos: Vec2,
}

impl Game {
    pub fn new() -> Game {
        Game {
            pos: Vec2 { x: 0., y: 0. },
        }
    }
}

impl event::EventHandler<ggez::GameError> for Game {
    fn update(&mut self, _ctx: &mut ggez::Context) -> Result<(), ggez::GameError> {
        // let dt = ctx.time.delta().;
        self.pos += Vec2::new(1., 1.);
        Ok(())
    }

    fn draw(&mut self, ctx: &mut ggez::Context) -> Result<(), ggez::GameError> {
        let mut canvas =
            graphics::Canvas::from_frame(ctx, graphics::Color::from([0.1, 0.2, 0.3, 1.0]));
        let circle = graphics::Mesh::new_circle(
            ctx,
            graphics::DrawMode::fill(),
            Vec2::new(0.0, 0.0),
            100.0,
            2.0,
            Color::WHITE,
        )?;
        canvas.draw(&circle, self.pos);

        canvas.finish(ctx)?;
        Ok(())
    }
}

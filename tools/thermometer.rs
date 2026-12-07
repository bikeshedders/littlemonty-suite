//! Draw the progress of the verified solutions on a fundraiser thermometer.

pub(super) struct Progress {
    pub(super) solved: usize,
    pub(super) total: usize,
    pub(super) goal: usize,
    pub(super) next_open: Option<usize>,
}

impl Progress {
    pub(super) fn description(&self) -> String {
        let status = match self.next_open {
            Some(bits) => format!("LittleMonty{bits} is the next open challenge."),
            None => "The suite is complete and the thermometer has burst!".into(),
        };
        format!(
            "{} of {} LittleMonty challenges solved. The goal is LittleMonty{}. {status}",
            self.solved, self.total, self.goal
        )
    }

    pub(super) fn svg(&self) -> String {
        let fraction = self.solved as f64 / self.total as f64;
        // The scale runs from y=148 (empty) to y=36 (full), above a bulb centered at (80, 170).
        let level = 148.0 - 112.0 * fraction;
        let radius = 14.0 + 21.0 * fraction;
        // Join the sides of the 16-unit-wide stem to the arc of the growing bulb.
        let neck = 170.0 - (radius * radius - 8.0 * 8.0).sqrt();
        let (intact, burst, label, status) = match self.next_open {
            Some(bits) => ("inline", "none", "Next open ", format!("LittleMonty{bits}")),
            None => ("none", "inline", "", "Suite complete!".into()),
        };
        format!(
            include_str!("thermometer.svg.in"),
            description = self.description(),
            solved = self.solved,
            total = self.total,
            goal = self.goal,
            percent = (100.0 * fraction).round() as usize,
            level = level,
            // The round cap extends four units above the centerline endpoint.
            liquid_end = level + 4.0,
            radius = radius,
            mercury_radius = radius - 3.8,
            neck = neck,
            intact = intact,
            burst = burst,
            label = label,
            status = status,
        )
    }
}

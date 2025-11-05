use plotters::prelude::*;
use std::error::Error;

pub fn plot_metrics(csv_path: &str, output_path: &str) -> anyhow::Result<()> {
    let mut rdr = csv::Reader::from_path(csv_path)?;
    let mut ticks = Vec::new();
    let mut mid_prices = Vec::new();
    let mut trades = Vec::new();
    let mut faults = Vec::new();

    for record in rdr.records() {
        let r = record?;
        ticks.push(r[0].parse::<u64>()?);
        mid_prices.push(r[1].parse::<f64>().unwrap_or(0.0));
        trades.push(r[3].parse::<usize>().unwrap_or(0));
        faults.push(r[4].parse::<usize>().unwrap_or(0));
    }

    let root = BitMapBackend::new(output_path, (1024, 768)).into_drawing_area();
    root.fill(&WHITE)?;

    let mut chart = ChartBuilder::on(&root)
        .caption("Exchange Metrics Over Time", ("sans-serif", 30))
        .margin(20)
        .x_label_area_size(30)
        .y_label_area_size(50)
        .build_cartesian_2d(0..*ticks.last().unwrap_or(&1), 90.0..110.0)?;

    chart
        .configure_mesh()
        .x_desc("Ticks")
        .y_desc("Mid Price")
        .draw()?;

    chart
        .draw_series(LineSeries::new(
            ticks.iter().zip(mid_prices.iter()).map(|(t, p)| (*t, *p)),
            &BLUE,
        ))?
        .label("Mid Price")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], BLUE));

    chart
        .draw_series(LineSeries::new(
            ticks
                .iter()
                .zip(faults.iter())
                .map(|(t, f)| (*t, 100.0 - *f as f64)),
            &RED,
        ))?
        .label("Faults")
        .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], RED));

    chart
        .configure_series_labels()
        .background_style(&WHITE)
        .draw()?;
    Ok(())
}

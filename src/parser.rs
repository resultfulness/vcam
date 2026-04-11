use std::fs;

use nalgebra::Vector3;

use crate::State;

enum ParseState {
    Vertices,
    Edges,
}

pub enum ParseError {
    FileNotFound,
    ValueInvalid(usize, String),
}

impl From<ParseError> for String {
    fn from(value: ParseError) -> Self {
        format!(
            "file parse error: {}",
            match value {
                ParseError::FileNotFound => "file not found".to_string(),
                ParseError::ValueInvalid(line, err) =>
                    format!("at line {line}: {err}"),
            }
        )
    }
}

impl State {
    pub fn from_file(filename: &str) -> Result<Self, ParseError> {
        let f = fs::read_to_string(filename)
            .map_err(|_| ParseError::FileNotFound)?;
        let lines = f.lines();

        let mut vertices = vec![];
        let mut edges = vec![];

        let mut parse_state = ParseState::Vertices;

        for (i, line) in lines.enumerate() {
            if line.starts_with("#") {
                continue;
            }
            if line.is_empty() {
                parse_state = ParseState::Edges;
                continue;
            }
            match parse_state {
                ParseState::Vertices => vertices.push(
                    parse_vertex(line)
                        .map_err(|e| ParseError::ValueInvalid(i + 1, e))?,
                ),
                ParseState::Edges => edges.push(
                    parse_edge(line)
                        .map_err(|e| ParseError::ValueInvalid(i + 1, e))?,
                ),
            }
        }

        for (i, (f, t)) in edges.iter().enumerate() {
            if *f >= vertices.len() || *t >= vertices.len() {
                return Err(ParseError::ValueInvalid(
                    vertices.len() + i + 2,
                    "edge from/to index out of bounds".to_string(),
                ));
            }
        }

        Ok(State::new(vertices, edges))
    }
}

fn parse_vertex(line: &str) -> Result<Vector3<f32>, String> {
    let mut vals = line.split_whitespace();

    let x = vals.next().ok_or("vertex missing x value")?;
    let y = vals.next().ok_or("vertex missing y value")?;
    let z = vals.next().ok_or("vertex missing z value")?;

    if vals.next().is_some() {
        return Err("vertex has too many vals in row".to_string());
    }

    let x: f32 = x.parse().or(Err("vertex has invalid value for x"))?;
    let y: f32 = y.parse().or(Err("vertex has invalid value for y"))?;
    let z: f32 = z.parse().or(Err("vertex has invalid value for z"))?;

    Ok(Vector3::new(x, y, z))
}

fn parse_edge(line: &str) -> Result<(usize, usize), String> {
    let mut vals = line.split_whitespace();

    let f = vals.next().ok_or("edge missing from index value")?;
    let t = vals.next().ok_or("edge missing to index value")?;

    if vals.next().is_some() {
        return Err("edge has too many vals in row".to_string());
    }

    let f: usize =
        f.parse().or(Err("edge has invalid value for from index"))?;
    let t: usize = t.parse().or(Err("edge has invalid value for to index"))?;

    Ok((f, t))
}

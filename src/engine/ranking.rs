use super::scoring::{self, BellaScore};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Category {
    Overall,
    SingleCore,
    MultiCore,
    Fp32,
    Fp64,
    Avx,
    Fma,
    MemoryRead,
    MemoryWrite,
    MemoryLatency,
}
impl Category {
    pub const ALL: [Self; 10] = [
        Self::Overall,
        Self::SingleCore,
        Self::MultiCore,
        Self::Fp32,
        Self::Fp64,
        Self::Avx,
        Self::Fma,
        Self::MemoryRead,
        Self::MemoryWrite,
        Self::MemoryLatency,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Overall => "Overall BellaScore",
            Self::SingleCore => "Single Core",
            Self::MultiCore => "Multi Core",
            Self::Fp32 => "FP32",
            Self::Fp64 => "FP64",
            Self::Avx => "AVX",
            Self::Fma => "FMA",
            Self::MemoryRead => "Memory Read",
            Self::MemoryWrite => "Memory Write",
            Self::MemoryLatency => "Memory Latency",
        }
    }
    pub fn score(self, s: &BellaScore) -> Option<f64> {
        match self {
            Self::Overall => s.overall,
            Self::SingleCore => s.single_core,
            Self::MultiCore => s.multi_core,
            Self::Fp32 => s.fp32,
            Self::Fp64 => s.fp64,
            Self::Avx => s.avx,
            Self::Fma => s.fma,
            Self::MemoryRead => s.memory_read,
            Self::MemoryWrite => s.memory_write,
            Self::MemoryLatency => s.memory_latency,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RankingEntry {
    pub report_path: PathBuf,
    pub score: BellaScore,
}
#[derive(Debug, Default)]
pub struct RankingDatabase {
    pub entries: Vec<RankingEntry>,
    pub skipped: usize,
}
impl RankingDatabase {
    pub fn load(directory: impl AsRef<Path>) -> Result<Self, String> {
        let mut db = Self::default();
        if !directory.as_ref().exists() {
            return Ok(db);
        }
        for file in std::fs::read_dir(directory).map_err(|e| e.to_string())? {
            let path = file.map_err(|e| e.to_string())?.path();
            if path.extension().and_then(|v| v.to_str()) != Some("json") {
                continue;
            }
            if !path
                .file_name()
                .and_then(|v| v.to_str())
                .is_some_and(|v| v.starts_with("benchmark-"))
            {
                continue;
            }
            match scoring::load(&path) {
                Ok(score) => db.entries.push(RankingEntry {
                    report_path: path,
                    score,
                }),
                Err(_) => db.skipped += 1,
            }
        }
        Ok(db)
    }
    pub fn ranked(&self, category: Category) -> Vec<&RankingEntry> {
        let mut rows: Vec<_> = self
            .entries
            .iter()
            .filter(|e| {
                category
                    .score(&e.score)
                    .is_some_and(|v| v.is_finite() && v > 0.0)
            })
            .collect();
        rows.sort_by(|a, b| {
            category
                .score(&b.score)
                .unwrap()
                .total_cmp(&category.score(&a.score).unwrap())
                .then_with(|| a.report_path.cmp(&b.report_path))
        });
        rows
    }
    pub fn best_per_cpu(&self, category: Category) -> Vec<&RankingEntry> {
        let mut seen = std::collections::HashSet::new();
        self.ranked(category)
            .into_iter()
            .filter(|e| seen.insert(e.score.cpu.clone()))
            .collect()
    }
}

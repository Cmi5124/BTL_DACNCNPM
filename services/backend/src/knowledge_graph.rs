//! Bounded Graph RAG over approved reference edges; deterministic BM25 reranking.
//! No embeddings, external index, learned reranker or new execution authority.
use crate::knowledge::{self, Entry, KnowledgeBase, Query};
use chrono::{NaiveDate, Utc};
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap, HashSet};

const CHUNK_CHARS: usize = 320;
const OVERLAP: usize = 40;
fn chunks(content: &str) -> Vec<String> {
    let chars = content.chars().collect::<Vec<_>>();
    let mut result = Vec::new();
    let mut start = 0;
    while start < chars.len() {
        let end = (start + CHUNK_CHARS).min(chars.len());
        result.push(chars[start..end].iter().collect());
        if end == chars.len() {
            break;
        }
        start = end - OVERLAP;
    }
    result
}
fn words(text: &str) -> Vec<String> {
    knowledge::normalized(text)
        .split_whitespace()
        .filter(|w| {
            w.len() > 1
                && ![
                    "la", "gi", "toi", "ban", "cho", "minh", "cua", "cac", "nhung", "va", "ve",
                    "duoc", "trong", "hien", "tai",
                ]
                .contains(w)
        })
        .map(str::to_owned)
        .collect()
}
pub fn retrieve_from(base: &KnowledgeBase, query: &Query, role: &str, date: NaiveDate) -> Value {
    let seed_result = base.retrieve(query, role, date);
    if ["UNAUTHORIZED", "INVALID_REQUEST"]
        .contains(&seed_result["status"].as_str().unwrap_or_default())
    {
        return seed_result;
    }
    let allowed = base
        .entries
        .iter()
        .filter(|e| {
            e.applicable_scope.iter().any(|r| r == role)
                && e.effective_from <= date
                && date <= e.valid_until
                && !base.entries.iter().any(|other| {
                    other.claim_key == e.claim_key
                        && other.authority < e.authority
                        && other.effective_from <= date
                        && date <= other.valid_until
                })
        })
        .collect::<Vec<_>>();
    let allowed = allowed
        .into_iter()
        .filter(|e| {
            query
                .category
                .as_ref()
                .is_none_or(|category| category == &e.category)
                && query
                    .knowledge_id
                    .as_ref()
                    .is_none_or(|id| id == &e.knowledge_id)
        })
        .collect::<Vec<_>>();
    let by_id = allowed
        .iter()
        .map(|e| (e.knowledge_id.as_str(), *e))
        .collect::<HashMap<_, _>>();
    let seeds = seed_result["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| e["entry"]["knowledge_id"].as_str())
        .collect::<BTreeSet<_>>();
    let mut distance = HashMap::new();
    let mut edges = Vec::new();
    for id in &seeds {
        distance.insert(*id, 0_usize);
        if let Some(entry) = by_id.get(id) {
            for linked in &entry.references {
                if by_id.contains_key(linked.as_str()) {
                    distance.entry(linked.as_str()).or_insert(1);
                    edges.push(json!({"from":id,"to":linked,"relation":"APPROVED_REFERENCE"}));
                }
            }
        }
    }
    let text = [
        query.keyword.as_deref(),
        query.knowledge_id.as_deref(),
        query.metric.as_deref(),
        query.intent.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");
    let terms = words(&text).into_iter().collect::<BTreeSet<_>>();
    struct Chunk<'a> {
        entry: &'a Entry,
        index: usize,
        content: String,
        tokens: Vec<String>,
    }
    let corpus = allowed
        .iter()
        .flat_map(|entry| {
            chunks(&entry.content)
                .into_iter()
                .enumerate()
                .map(|(index, content)| {
                    let tokens = words(&format!(
                        "{} {} {}",
                        entry.title,
                        entry.aliases.join(" "),
                        content
                    ));
                    Chunk {
                        entry,
                        index,
                        content,
                        tokens,
                    }
                })
        })
        .collect::<Vec<_>>();
    let avg = (corpus.iter().map(|c| c.tokens.len()).sum::<usize>() as f64
        / (corpus.len().max(1) as f64))
        .max(1.0);
    let frequencies = terms
        .iter()
        .map(|term| {
            (
                term,
                corpus.iter().filter(|c| c.tokens.contains(term)).count(),
            )
        })
        .collect::<HashMap<_, _>>();
    let mut ranked = Vec::new();
    for chunk in &corpus {
        let mut score = 0.0;
        for term in &terms {
            let tf = chunk.tokens.iter().filter(|w| *w == term).count() as f64;
            if tf == 0.0 {
                continue;
            }
            let df = *frequencies.get(term).unwrap_or(&0) as f64;
            let n = corpus.len() as f64;
            let idf = (1.0 + (n - df + 0.5) / (df + 0.5)).ln();
            score += idf * tf * 2.2 / (tf + 1.2 * (0.25 + 0.75 * chunk.tokens.len() as f64 / avg));
        }
        let hop = distance.get(chunk.entry.knowledge_id.as_str()).copied();
        if let Some(hop) = hop {
            score += if hop == 0 { 10.0 } else { 1.5 };
        }
        if score > 0.0 && score.is_finite() {
            ranked.push((score, chunk, hop));
        }
    }
    ranked.sort_by(|a, b| {
        b.0.total_cmp(&a.0)
            .then(a.1.entry.authority.cmp(&b.1.entry.authority))
            .then(a.1.entry.knowledge_id.cmp(&b.1.entry.knowledge_id))
            .then(a.1.index.cmp(&b.1.index))
    });
    // Lexical candidates can seed a reference traversal even without an exact alias.
    let roots = ranked
        .iter()
        .take(3)
        .map(|(_, chunk, _)| chunk.entry.knowledge_id.as_str())
        .collect::<BTreeSet<_>>();
    for root in roots {
        if let Some(entry) = by_id.get(root) {
            for linked in &entry.references {
                if !by_id.contains_key(linked.as_str()) {
                    continue;
                }
                if !edges
                    .iter()
                    .any(|edge| edge["from"] == root && edge["to"] == linked.as_str())
                {
                    edges.push(json!({"from":root,"to":linked,"relation":"APPROVED_REFERENCE"}));
                }
                for chunk in corpus.iter().filter(|c| c.entry.knowledge_id == *linked) {
                    if let Some(existing) = ranked.iter_mut().find(|(_, candidate, _)| {
                        candidate.entry.knowledge_id == *linked && candidate.index == chunk.index
                    }) {
                        if existing.2.is_none() {
                            existing.0 += 1.5;
                            existing.2 = Some(1);
                        }
                    } else {
                        ranked.push((1.5, chunk, Some(1)));
                    }
                }
            }
        }
    }
    ranked.sort_by(|a, b| {
        b.0.total_cmp(&a.0)
            .then(a.1.entry.authority.cmp(&b.1.entry.authority))
            .then(a.1.entry.knowledge_id.cmp(&b.1.entry.knowledge_id))
            .then(a.1.index.cmp(&b.1.index))
    });
    let budget = query.max_context_bytes.unwrap_or(4096).min(4096);
    let top = query.top_k.unwrap_or(3).min(5);
    let mut used = 0;
    let mut selected = Vec::new();
    for (score, chunk, hop) in ranked {
        if selected.len() == top {
            break;
        }
        let source = base
            .sources
            .iter()
            .find(|s| s.id == chunk.entry.source)
            .expect("validated source");
        let value = json!({"chunk_id":format!("{}:{}:{}",chunk.entry.knowledge_id,chunk.entry.version,chunk.index),"knowledge_id":chunk.entry.knowledge_id,"version":chunk.entry.version,"title":chunk.entry.title,"content":chunk.content,"source":source,"authority":chunk.entry.authority,"graph_distance":hop,"rerank_score":score});
        let size = value.to_string().len();
        if used + size > budget {
            continue;
        }
        used += size;
        selected.push(value);
    }
    json!({"status":if selected.is_empty(){"NOT_FOUND"}else{"FOUND"},"engine":"GRAPH_REFERENCE_CHUNKS_BM25_V1","knowledge_version":base.version,"chunks":selected,"context_bytes":used,"maximum_context_bytes":budget,"chunk_chars":CHUNK_CHARS,"overlap_chars":OVERLAP,"maximum_graph_hops":1,"edges":edges,"reranker":"DETERMINISTIC_BM25_WITH_AUTHORITY_AND_GRAPH_BOOST","learned_reranker":false,"execution_authority":false})
}
pub fn retrieve(query: &Query, role: &str) -> Value {
    match KnowledgeBase::parse(knowledge::EMBEDDED) {
        Ok(base) => retrieve_from(
            &base,
            query,
            role,
            Utc::now()
                .with_timezone(&chrono::FixedOffset::east_opt(7 * 3600).expect("Vietnam offset"))
                .date_naive(),
        ),
        Err(_) => json!({"status":"KNOWLEDGE_UNAVAILABLE","chunks":[],"execution_authority":false}),
    }
}

// Preserve legacy exact/alias retrieval. Graph candidates may recover missing
// wording, but the answer still receives the original approved entry in full.
pub fn retrieve_augmented(query: &Query, role: &str) -> Value {
    let Ok(base) = KnowledgeBase::parse(knowledge::EMBEDDED) else {
        return json!({"status":"KNOWLEDGE_UNAVAILABLE","entries":[]});
    };
    let date = Utc::now()
        .with_timezone(&chrono::FixedOffset::east_opt(7 * 3600).expect("Vietnam offset"))
        .date_naive();
    let mut result = base.retrieve(query, role, date);
    if ["INVALID_REQUEST", "UNAUTHORIZED"].contains(&result["status"].as_str().unwrap_or_default())
    {
        return result;
    }
    let graph = retrieve_from(&base, query, role, date);
    if result["status"] == "NOT_FOUND" && graph["status"] == "FOUND" {
        let mut ids = HashSet::new();
        let mut entries = Vec::new();
        let mut used = 0;
        let budget = query.max_context_bytes.unwrap_or(8192);
        for chunk in graph["chunks"].as_array().into_iter().flatten() {
            let Some(id) = chunk["knowledge_id"].as_str() else {
                continue;
            };
            if !ids.insert(id) {
                continue;
            }
            let Some(entry) = base.entries.iter().find(|e| {
                e.knowledge_id == id
                    && e.applicable_scope.iter().any(|r| r == role)
                    && e.effective_from <= date
                    && date <= e.valid_until
            }) else {
                continue;
            };
            let Some(source) = base.sources.iter().find(|s| s.id == entry.source) else {
                continue;
            };
            let value = json!({"entry":entry,"source":source});
            let size = value.to_string().len();
            if used + size <= budget {
                used += size;
                entries.push(value);
            }
        }
        if !entries.is_empty() {
            result["status"] = json!(if entries.len() < ids.len() {
                "PARTIAL"
            } else {
                "FOUND"
            });
            result["returned"] = json!(entries.len());
            result["matched"] = json!(ids.len());
            result["entries"] = json!(entries);
            result["context_bytes"] = json!(used);
        }
    }
    result["retrieval"] = graph;
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_chunks_have_bounded_overlap_and_reconstruct_source() {
        let text = "Tiếng Việt và dữ liệu kho. ".repeat(40);
        let parts = chunks(&text);
        assert!(parts.len() > 1);
        assert!(parts.iter().all(|p| p.chars().count() <= CHUNK_CHARS));
        let joined = parts
            .iter()
            .enumerate()
            .map(|(i, p)| {
                p.chars()
                    .skip(if i == 0 { 0 } else { OVERLAP })
                    .collect::<String>()
            })
            .collect::<String>();
        assert_eq!(joined, text);
    }
    #[test]
    fn graph_traversal_and_rerank_never_expose_hidden_or_stale_nodes() {
        let mut base = KnowledgeBase::parse(knowledge::EMBEDDED).unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 12, 5).unwrap();
        base.entries[0].references = vec!["K3-WAREHOUSES".into()];
        let query = Query {
            keyword: Some("SKU".into()),
            top_k: Some(3),
            max_context_bytes: Some(2048),
            ..Query::default()
        };
        let first = retrieve_from(&base, &query, "STAFF", date);
        assert_eq!(first["status"], "FOUND");
        assert!(!first.to_string().contains("K3-WAREHOUSES"));
        assert!(first["context_bytes"].as_u64().unwrap() <= 2048);
        assert!(
            first["chunks"]
                .as_array()
                .unwrap()
                .iter()
                .any(|c| c["knowledge_id"] == "K1-SKU")
        );
        assert_eq!(first, retrieve_from(&base, &query, "STAFF", date));
        assert_eq!(
            retrieve_from(&base, &query, "UNKNOWN", date)["status"],
            "UNAUTHORIZED"
        );
        for entry in &mut base.entries {
            entry.valid_until = NaiveDate::from_ymd_opt(2026, 12, 4).unwrap();
        }
        assert!(
            retrieve_from(&base, &query, "STAFF", date)["chunks"]
                .as_array()
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn reference_cycles_stop_at_one_hop_and_ranking_is_reproducible() {
        let mut base = KnowledgeBase::parse(knowledge::EMBEDDED).unwrap();
        let date = NaiveDate::from_ymd_opt(2026, 12, 5).unwrap();
        let flow = base
            .entries
            .iter_mut()
            .find(|e| e.knowledge_id == "K1-FLOW")
            .unwrap();
        flow.references = vec!["K2-LIFECYCLE".into()];
        let lifecycle = base
            .entries
            .iter_mut()
            .find(|e| e.knowledge_id == "K2-LIFECYCLE")
            .unwrap();
        lifecycle.references = vec!["K1-FLOW".into()];
        let query = Query {
            knowledge_id: Some("K1-FLOW".into()),
            keyword: Some("nhập xuất kho phiếu".into()),
            top_k: Some(5),
            ..Query::default()
        };
        // Explicit IDs remain hard filters even when the matching node links elsewhere.
        let first = retrieve_from(&base, &query, "ADMIN", date);
        assert!(first["edges"].as_array().unwrap().is_empty());
        assert!(
            first["chunks"]
                .as_array()
                .unwrap()
                .iter()
                .all(|c| c["knowledge_id"] == "K1-FLOW")
        );
        let query = Query {
            knowledge_id: None,
            ..query
        };
        let first = retrieve_from(&base, &query, "ADMIN", date);
        for _ in 0..32 {
            assert_eq!(first, retrieve_from(&base, &query, "ADMIN", date));
        }
        assert!(
            first["chunks"]
                .as_array()
                .unwrap()
                .iter()
                .all(|c| c["graph_distance"].as_u64().is_none_or(|d| d <= 1))
        );
        let invalid = Query {
            top_k: Some(0),
            ..query
        };
        assert_eq!(
            retrieve_from(&base, &invalid, "ADMIN", date)["status"],
            "INVALID_REQUEST"
        );
    }
}

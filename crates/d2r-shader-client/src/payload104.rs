//! Copy of the project's own d2r-shader-iridia payload104.rs. `controlled` returns the
//! translator's payload; the qualification plan text comes from the translator identity.
//! Immutable CPU payload. Serialized evidence is consistency data, never device or source admission.
use crate::{Error,Result,sha256};
use serde::{Serialize,Deserialize};
use std::sync::Arc;
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(tag="kind",deny_unknown_fields)]
pub enum ShaderPayload104 {
    Wgsl { text:Arc<str> },
    /// Only the qualification factory may consume this; no original source receipt.
    AuthoredSpirv { words:Arc<[u32]> },
    /// Internal Naga coordinates; final backend conversion is still required.
    ControlledSpirv { words:Arc<[u32]>, evidence:PrecisionEvidence104 },
}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrecisionEvidence104 {
    source_sha256:Option<String>, receipt:String, correspondence:String, qualification:String,
    primase_package:String, stock_package:String, final_module:String,
    /// R2 (carrier rule 4) integer NoContraction targets the writer dropped from these words
    /// (result ids, this writer execution's record). Every re-import restores exactly these controls, so
    /// the final module keeps every source control. Absent (empty) for modules without integer drops.
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    r2_dropped_integer_no_contraction:Vec<u32>,
}
impl ShaderPayload104 {
    /// The translator built this payload from the precise artifact (GPL `controlled`).
    pub fn controlled(c:&crate::precision_carrier::PreparedSpirv)->Result<Self>{
        c.wire().controlled.clone()
    }
    pub fn source_sha256(&self)->Option<&str>{match self{Self::ControlledSpirv{evidence,..}=>evidence.source_sha256.as_deref(),_=>None}}
    pub fn kind(&self)->&'static str {match self {Self::Wgsl{..}=>"wgsl",Self::AuthoredSpirv{..}=>"authored-spirv104",Self::ControlledSpirv{..}=>"controlled-spirv104"}}
    /// Includes precision evidence as well as bytes; CacheIdentity binds this digest.
    /// deps-opus 1209 loadhash: computed once per payload buffer (shared by every clone) and
    /// remembered while it lives ([`PayloadDigests1209`]); same value as before.
    pub fn bytes_sha256(&self)->String{self.memo1209(Digest1209::Bytes,||self.bytes_sha256_now())}
    fn bytes_sha256_now(&self)->String{match self{Self::Wgsl{text}=>sha256(text.as_bytes()),Self::AuthoredSpirv{words}|Self::ControlledSpirv{words,..}=>sha256(&words.iter().flat_map(|w|w.to_le_bytes()).collect::<Vec<_>>())}}
    /// deps-opus 1209 loadhash: memoised like [`Self::bytes_sha256`] (keyed by the buffer, the variant and
    /// the evidence, everything the canonical form holds); same value as before.
    pub fn digest(&self)->String {self.memo1209(Digest1209::Canonical,||crate::canonical_metadata_sha256(self).expect("payload serializes"))}
    pub fn wgsl(&self)->Result<&str>{match self {Self::Wgsl{text}=>Ok(text),_=>Err(Error::Unsupported("controlled payload has no WGSL representation".into()))}}
    pub fn module(&self)->Result<naga::Module>{
        match self {
            Self::Wgsl{text}=>naga::front::wgsl::parse_str(text).map_err(|e|Error::Validation(e.emit_to_string(text))),
            // An R2 module cannot carry integer NoContraction in its words; the payload's record restores
            // exactly those controls through the same checked restore as `prepare_spirv`.
            Self::ControlledSpirv{words,evidence} if !evidence.r2_dropped_integer_no_contraction.is_empty()=>{
                let (mut m,report)=naga::front::spv::Frontend::new(words.iter().copied(),&Self::import_options()).parse_with_report().map_err(|e|Error::Validation(e.to_string()))?;
                crate::precision_carrier::restore_r2_dropped_integers(&mut m,&report,&evidence.r2_dropped_integer_no_contraction).map_err(Error::Validation)?;
                Ok(m)
            }
            Self::ControlledSpirv{words,..}|Self::AuthoredSpirv{words}=>naga::front::spv::Frontend::new(words.iter().copied(),&Self::import_options()).parse().map_err(|e|Error::Validation(e.to_string())),
        }
    }
    fn import_options()->naga::front::spv::Options{naga::front::spv::Options{adjust_coordinate_space:false,strict_capabilities:true,block_ctx_dump_prefix:None}}
    pub fn validate(&self)->Result<()> {
        let m=self.module()?;
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(),naga::valid::Capabilities::all()).validate(&m).map_err(|e|Error::Validation(format!("final payload module: {e:?}")))?;
        if let Self::ControlledSpirv{evidence,..}=self {
            if evidence.stock_package!="95ccfe0995d3a31d39edc6208039bd44d8bbe14a998fa2340ea1a5036bc8ee82" || evidence.primase_package!="8cbf6658602ecb8f480292ac77f6fc9155b9f9462d23019318be73777dbdbe10" || evidence.final_module!=sha256(format!("{m:?}").as_bytes()) || evidence.qualification!=crate::rpc::identity()?.qualification_plan || evidence.receipt.is_empty() || evidence.correspondence.is_empty() {
                return Err(Error::Identity("controlled payload package/module/qualification".into()))
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------
// deps-opus 1209 loadhash (user decision 2026-12-09: no large-data hashing on load): a payload's
// `bytes_sha256` / `digest` used to convert and hash the whole SPIR-V (or serialize it to JSON and
// hash that) on every call, several times per stage per join (receipts, cache keys). The values are
// now remembered per payload buffer. The words / text sit behind an `Arc` that every clone shares
// and that cannot change (the variants hold `Arc<[u32]>` / `Arc<str>`, and `Arc::get_mut` refuses
// while the memo holds a weak reference), so a live buffer with the same address, length, variant
// and evidence has the same digests. Nothing is serialized, compared or printed: the enum is
// unchanged (no field added), so its serde form, `PartialEq` and `Debug` stay as they were.
#[derive(Clone,Copy,PartialEq,Eq)]
enum Digest1209 { Bytes, Canonical }
enum Buffer1209 { Words(std::sync::Weak<[u32]>), Text(std::sync::Weak<str>) }
impl Buffer1209 {
    fn alive(&self)->bool{match self{Self::Words(w)=>w.strong_count()>0,Self::Text(w)=>w.strong_count()>0}}
}
/// One remembered payload buffer (see the section comment).
struct PayloadDigests1209 {
    at:usize, len:usize, variant:u8, evidence:Option<PrecisionEvidence104>, live:Buffer1209,
    bytes:Option<String>, canonical:Option<String>,
}
impl PayloadDigests1209 {
    fn slot(&mut self,which:Digest1209)->&mut Option<String>{match which{Digest1209::Bytes=>&mut self.bytes,Digest1209::Canonical=>&mut self.canonical}}
}
static PAYLOAD_DIGESTS1209:std::sync::Mutex<Vec<PayloadDigests1209>>=std::sync::Mutex::new(Vec::new());
fn payload_digests1209()->std::sync::MutexGuard<'static,Vec<PayloadDigests1209>>{
    let mut g=PAYLOAD_DIGESTS1209.lock().unwrap_or_else(|p|p.into_inner());
    // A dead entry would keep its buffer allocation reserved; drop it on every use.
    g.retain(|e|e.live.alive());
    g
}
impl ShaderPayload104 {
    /// (buffer address, length in elements, variant, evidence) of this payload.
    fn key1209(&self)->(usize,usize,u8,Option<&PrecisionEvidence104>){
        match self{
            Self::Wgsl{text}=>(text.as_ptr() as usize,text.len(),0,None),
            Self::AuthoredSpirv{words}=>(words.as_ptr() as usize,words.len(),1,None),
            Self::ControlledSpirv{words,evidence}=>(words.as_ptr() as usize,words.len(),2,Some(evidence)),
        }
    }
    fn live1209(&self)->Buffer1209{
        match self{
            Self::Wgsl{text}=>Buffer1209::Text(Arc::downgrade(text)),
            Self::AuthoredSpirv{words}|Self::ControlledSpirv{words,..}=>Buffer1209::Words(Arc::downgrade(words)),
        }
    }
    fn memo1209(&self,which:Digest1209,compute:impl FnOnce()->String)->String{
        let (at,len,variant,evidence)=self.key1209();
        let same=|e:&PayloadDigests1209|e.at==at&&e.len==len&&e.variant==variant&&e.evidence.as_ref()==evidence;
        if let Some(v)=payload_digests1209().iter_mut().find(|e|same(&**e)).and_then(|e|e.slot(which).clone()){
            return v;
        }
        let v=compute();
        let mut g=payload_digests1209();
        let i=match g.iter().position(|e|same(e)){
            Some(i)=>i,
            None=>{
                g.push(PayloadDigests1209{at,len,variant,evidence:evidence.cloned(),live:self.live1209(),bytes:None,canonical:None});
                g.len()-1
            }
        };
        *g[i].slot(which)=Some(v.clone());
        v
    }
}

/// deps-opus 1209 loadhash: the memoised source helpers of `source.rs` (the crate root re-exports
/// only the older names; `lib.rs` is outside this change). See each item's documentation.
pub mod source1209 {
    pub use crate::source::{extract_original_from, extract_original_shared, extract_span, remember_sha256_shared, sha256_memo, sha256_shared};
}

#[cfg(test)]
mod digest_memo_tests1209 {
    use super::*;

    fn words(n: u32) -> Arc<[u32]> {
        (0..n).map(|i| i.wrapping_mul(2654435761)).collect::<Vec<_>>().into()
    }

    /// The memoised digests equal a fresh computation, for the original and its clones, on every call.
    #[test]
    fn memoised_payload_digests_equal_fresh1209() {
        for p in [ShaderPayload104::Wgsl { text: Arc::from("@compute @workgroup_size(1) fn main() {}") }, ShaderPayload104::AuthoredSpirv { words: words(4096) }] {
            let fresh_bytes = p.bytes_sha256_now();
            let fresh_digest = crate::canonical_metadata_sha256(&p).unwrap();
            let c = p.clone();
            for _ in 0..3 {
                assert_eq!(p.bytes_sha256(), fresh_bytes);
                assert_eq!(c.bytes_sha256(), fresh_bytes);
                assert_eq!(p.digest(), fresh_digest);
                assert_eq!(c.digest(), fresh_digest);
            }
        }
    }

    /// Another buffer with other content, or the same words under another variant, never reuses a value.
    #[test]
    fn memo_is_keyed_by_buffer_and_variant1209() {
        let a = ShaderPayload104::AuthoredSpirv { words: words(64) };
        let b = ShaderPayload104::AuthoredSpirv { words: words(65) };
        assert_ne!(a.bytes_sha256(), b.bytes_sha256());
        assert_eq!(b.bytes_sha256(), b.bytes_sha256_now());
        // Equal content in another allocation: equal values (computed for that buffer).
        let a2 = ShaderPayload104::AuthoredSpirv { words: words(64) };
        assert_eq!(a.bytes_sha256(), a2.bytes_sha256());
        assert_eq!(a.digest(), a2.digest());
        // Same words Arc under another variant or other evidence: equal bytes digest, canonical digest
        // of that payload (the kind tag and the evidence are in the canonical form).
        let ShaderPayload104::AuthoredSpirv { words: shared } = &a else { unreachable!() };
        let evidence = |receipt: &str| PrecisionEvidence104 {
            source_sha256: None, receipt: receipt.into(), correspondence: "c".into(), qualification: "q".into(),
            primase_package: "p".into(), stock_package: "s".into(), final_module: "f".into(), r2_dropped_integer_no_contraction: vec![],
        };
        let c1 = ShaderPayload104::ControlledSpirv { words: shared.clone(), evidence: evidence("r1") };
        let c2 = ShaderPayload104::ControlledSpirv { words: shared.clone(), evidence: evidence("r2") };
        for p in [&c1, &c2, &c1, &c2] {
            assert_eq!(p.bytes_sha256(), a.bytes_sha256());
            assert_eq!(p.digest(), crate::canonical_metadata_sha256(p).unwrap());
        }
        assert_ne!(c1.digest(), c2.digest());
        assert_ne!(c1.digest(), a.digest());
        // A dropped buffer leaves the memo on its next use; a new payload is computed afresh.
        let gone = {
            let t = ShaderPayload104::AuthoredSpirv { words: words(128) };
            t.bytes_sha256()
        };
        let again = ShaderPayload104::AuthoredSpirv { words: words(128) };
        assert_eq!(again.bytes_sha256(), gone);
        assert!(payload_digests1209().iter().all(|e| e.live.alive()));
    }
}

//! `{{#block}}`/`{{contentFor}}`, and `blockHelperMissing`/`helperMissing`.

use super::*;

// ---------------------------------------------------------------------------
// block / contentFor — express-hbs' template-hierarchy escape hatch
// ---------------------------------------------------------------------------

/// Shared store for `{{#contentFor "x"}}…{{/contentFor}}` → `{{block "x"}}`.
/// A render pass fills it, and the layout pass reads it back, which is why
/// it has to outlive a single template render.
pub type BlockStore = Arc<std::sync::Mutex<HashMap<String, String>>>;

pub struct ContentFor {
    pub blocks: BlockStore,
}
impl HelperDef for ContentFor {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        _out: &mut dyn Output,
    ) -> HelperResult {
        let Some(name) = h.param(0).and_then(|p| p.value().as_str()).map(str::to_string) else {
            return Ok(());
        };
        let mut buf = handlebars::StringOutput::new();
        if let Some(t) = h.template() {
            t.render(r, ctx, rc, &mut buf)?;
        }
        let body = buf.into_string().unwrap_or_default();
        if let Ok(mut blocks) = self.blocks.lock() {
            blocks.entry(name).or_default().push_str(&body);
        }
        Ok(())
    }
}

pub struct BlockHelper {
    pub blocks: BlockStore,
}
impl HelperDef for BlockHelper {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let Some(name) = h.param(0).and_then(|p| p.value().as_str()) else {
            return Ok(());
        };
        let body = self.blocks.lock().ok().and_then(|b| b.get(name).cloned());
        match body {
            Some(body) if !body.is_empty() => out.write(&body)?,
            // no contentFor filled this block: fall back to the default body
            _ => {
                if let Some(t) = h.template() {
                    t.render(r, ctx, rc, out)?;
                }
            }
        }
        Ok(())
    }
}


// ---------------------------------------------------------------------------
// blockHelperMissing / helperMissing — handlebars.js semantics that
// handlebars-rust omits: `{{#post}}...{{/post}}` renders the block with the
// value of `post` as context when truthy, else the inverse branch.
// ---------------------------------------------------------------------------

/// `{{#primary_tag}}…{{/primary_tag}}` — a block opened on a value rather than
/// a helper, which handlebars.js routes here.
///
/// It follows handlebars.js's own `blockHelperMissing`: an array iterates like
/// `{{#each}}`, any other truthy value becomes the block's context, and
/// anything falsy — including an empty array — renders the inverse.
///
/// The value normally comes from the block's name, but an explicit parameter
/// wins when there is one. That is what lets the preprocessor express
/// `{{#../primary_tag}}`, whose name is a path handlebars-rust's grammar will
/// not accept in that position; see
/// [`crate::preprocess::rewrite_path_blocks`].
pub struct BlockHelperMissing;
impl HelperDef for BlockHelperMissing {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        let val = match h.param(0) {
            Some(p) => p.value().clone(),
            None => rc.evaluate(ctx, h.name()).map(|v| v.as_json().clone()).unwrap_or(Value::Null),
        };
        let truthy = match &val {
            Value::Null | Value::Bool(false) => false,
            Value::String(s) => !s.is_empty() && s != "0",
            Value::Array(a) => !a.is_empty(),
            _ => true,
        };
        if !truthy {
            if let Some(t) = h.inverse() {
                t.render(r, ctx, rc, out)?;
            }
            return Ok(());
        }

        let Some(t) = h.template() else { return Ok(()) };
        match val {
            // `{{#posts}}` over a list is `{{#each posts}}`, down to the loop
            // variables the body can read
            Value::Array(items) => {
                rc.push_block(handlebars::BlockContext::new());
                let last = items.len() - 1;
                for (i, item) in items.into_iter().enumerate() {
                    if let Some(block) = rc.block_mut() {
                        block.set_base_value(item);
                        block.set_local_var("index", i.into());
                        block.set_local_var("number", (i + 1).into());
                        block.set_local_var("first", (i == 0).into());
                        block.set_local_var("last", (i == last).into());
                        block.set_local_var("even", (i % 2 == 1).into());
                        block.set_local_var("odd", (i % 2 == 0).into());
                    }
                    t.render(r, ctx, rc, out)?;
                }
                rc.pop_block();
            }
            other => {
                let mut block = handlebars::BlockContext::new();
                block.set_base_value(other);
                rc.push_block(block);
                t.render(r, ctx, rc, out)?;
                rc.pop_block();
            }
        }
        Ok(())
    }
}

pub struct HelperMissing;
impl HelperDef for HelperMissing {
    fn call<'reg: 'rc, 'rc>(
        &self,
        h: &Helper<'rc>,
        _r: &'reg Handlebars<'reg>,
        ctx: &'rc Context,
        rc: &mut RenderContext<'reg, 'rc>,
        out: &mut dyn Output,
    ) -> HelperResult {
        // unknown helper with params: evaluate its name as a value path
        let name = h.name().to_string();
        let val = rc
            .evaluate(ctx, &name)
            .map(|v| v.as_json().clone())
            .unwrap_or(Value::Null);
        let s = match val {
            Value::String(s) => s,
            Value::Null => String::new(),
            other => other.to_string(),
        };
        out.write(&s)?;
        Ok(())
    }
}

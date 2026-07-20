import { ROOT_VARS } from "../config";

export const APP_CSS =
  ROOT_VARS +
  `:host{--lh-danger:#9a493a}
.lh-backdrop{position:fixed;inset:0;background:rgba(20,24,31,.56);opacity:0;pointer-events:none;transition:opacity .16s cubic-bezier(.23,1,.32,1)}
.lh-backdrop[data-open="true"]{opacity:1;pointer-events:auto}
.lh-panel{position:fixed;left:50%;top:50%;width:min(880px,calc(100vw - 32px));max-height:calc(100vh - 32px);transform:translate(-50%,calc(-50% + 8px));opacity:0;pointer-events:none;display:flex;flex-direction:column;overflow:hidden;background:var(--lh-surface);color:var(--lh-text);border:1px solid var(--lh-border);border-radius:var(--lh-radius);box-shadow:0 24px 80px rgba(20,24,31,.26);font-family:var(--lh-font);font-size:14px;line-height:1.5;-webkit-font-smoothing:antialiased;transition:opacity .16s cubic-bezier(.23,1,.32,1),transform .16s cubic-bezier(.23,1,.32,1)}
.lh-panel[data-open="true"]{opacity:1;pointer-events:auto;transform:translate(-50%,-50%)}
.lh-panel *{box-sizing:border-box}
.lh-header{display:flex;align-items:center;justify-content:space-between;gap:16px;min-height:56px;padding:9px 16px;border-bottom:1px solid var(--lh-border)}
.lh-brand{display:flex;align-items:center;gap:10px;min-width:0}
.lh-mark{position:relative;width:30px;height:14px;border-left:11px solid var(--lh-primary);border-right:11px solid var(--lh-secondary)}
.lh-mark:after{content:"";position:absolute;left:3px;top:0;width:2px;height:14px;background:var(--lh-text)}
.lh-brand strong{display:block;font-size:13px}
.lh-brand span{display:block;color:var(--lh-muted);font-size:10px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.lh-close{all:unset;cursor:pointer;display:grid;place-items:center;width:36px;height:36px;border:1px solid var(--lh-border);border-radius:var(--lh-radius);font-size:20px;color:var(--lh-muted)}
.lh-close:hover{background:var(--lh-surface-2);color:var(--lh-text)}
.lh-body{overflow:auto;padding:24px 28px 28px}
.lh-kicker{margin:0 0 5px;color:var(--lh-primary);font-size:10px;font-weight:700;letter-spacing:.14em;text-transform:uppercase}
.lh-heading{margin:0;font-size:clamp(24px,3vw,30px);letter-spacing:-.05em;line-height:1.12;text-wrap:balance}
.lh-heading:focus{outline:0}
.lh-lede{max-width:700px;margin:8px 0 0;color:var(--lh-muted);font-size:13px;line-height:1.55;text-wrap:pretty}
.lh-entry{display:grid;gap:16px;margin-top:20px}
.lh-package{min-width:0;border:1px solid var(--lh-border);background:var(--lh-surface)}
.lh-summary{display:flex;align-items:flex-end;justify-content:space-between;gap:24px;padding:18px 20px;background:var(--lh-surface-2)}
.lh-summary>div:first-child>span{display:block;margin-bottom:5px;color:var(--lh-muted);font-size:9px;font-weight:700;letter-spacing:.12em;text-transform:uppercase}
.lh-total{font-size:34px;line-height:1;font-weight:700;letter-spacing:-.06em;font-variant-numeric:tabular-nums}
.lh-summary-note{text-align:right}
.lh-summary-note strong,.lh-summary-note span{display:block}
.lh-summary-note strong{font-size:12px}
.lh-summary-note span{margin-top:2px;color:var(--lh-muted);font-size:10px}
.lh-badge{padding:4px 7px;border:1px solid var(--lh-border);border-radius:var(--lh-radius);font-size:9px;font-weight:700;letter-spacing:.08em;text-transform:uppercase}
.lh-badge[data-tone="green"]{color:var(--lh-success);border-color:color-mix(in oklab,var(--lh-success) 40%,var(--lh-border))}
.lh-badge[data-tone="brass"]{color:var(--lh-secondary)}
.lh-scope-group{padding:0 20px}
.lh-scope-group[data-kind="addon"]{border-top:1px solid var(--lh-border);background:color-mix(in oklab,var(--lh-secondary) 5%,var(--lh-surface))}
.lh-scope-heading{display:flex;align-items:center;justify-content:space-between;gap:16px;padding:13px 0 9px}
.lh-scope-heading strong{font-size:10px;letter-spacing:.06em;text-transform:uppercase}
.lh-scope-heading span{color:var(--lh-muted);font-size:9px}
.lh-items{border:0}
.lh-item{display:grid;grid-template-columns:minmax(0,1fr) auto;gap:20px;padding:12px 0;border-top:1px solid color-mix(in oklab,var(--lh-border) 72%,transparent)}
.lh-item strong{display:block;font-size:13px;line-height:1.35}
.lh-item small{display:block;max-width:520px;margin-top:3px;color:var(--lh-muted);font-size:11px;line-height:1.45}
.lh-item-value{padding-top:1px;text-align:right;font-size:13px;font-weight:700;font-variant-numeric:tabular-nums}
.lh-item-value small{white-space:nowrap}
.lh-entry-meta{display:flex;justify-content:space-between;gap:16px;padding:11px 20px;border-top:1px solid var(--lh-border);color:var(--lh-muted);background:color-mix(in oklab,var(--lh-surface-2) 55%,var(--lh-surface));font-size:10px}
.lh-entry-meta a{color:var(--lh-primary);font-weight:700}
.lh-card{padding:18px;border:1px solid var(--lh-border);background:var(--lh-surface)}
.lh-card h2{margin:0 0 6px;font-size:17px;letter-spacing:-.025em}
.lh-card p{margin:0 0 14px;color:var(--lh-muted);font-size:11px}
.lh-start{display:grid;grid-template-columns:minmax(220px,.8fr) minmax(360px,1.2fr);gap:28px;align-items:start;padding:20px;border:1px solid var(--lh-border);background:var(--lh-surface-2)}
.lh-start h2{margin:0 0 5px;font-size:18px;letter-spacing:-.03em}
.lh-start-copy p{max-width:340px;margin:0;color:var(--lh-muted);font-size:11px;line-height:1.5}
.lh-start-fields{min-width:0}
.lh-label{display:block;margin-bottom:5px;font-size:10px;font-weight:700;letter-spacing:.06em;text-transform:uppercase}
.lh-email-row{display:grid;grid-template-columns:minmax(0,1fr) auto;gap:8px}
.lh-input{width:100%;min-height:46px;border:1px solid var(--lh-border);border-radius:var(--lh-radius);padding:9px 11px;background:color-mix(in oklab,var(--lh-text) 4%,var(--lh-surface));color:var(--lh-text);font:inherit;outline:0}
.lh-input:focus{border-color:var(--lh-primary);box-shadow:0 0 0 2px color-mix(in oklab,var(--lh-primary) 18%,transparent)}
.lh-button{all:unset;box-sizing:border-box;cursor:pointer;display:inline-flex;align-items:center;justify-content:center;min-height:44px;padding:8px 14px;border:1px solid var(--lh-border);border-radius:var(--lh-radius);font-weight:700;font-size:12px;text-align:center}
.lh-button:hover{background:var(--lh-surface-2)}
.lh-button[data-kind="primary"]{background:var(--lh-primary);border-color:var(--lh-primary);color:var(--lh-on-primary)}
.lh-button[data-kind="primary"]:hover{filter:brightness(1.06)}
.lh-button[data-kind="danger"]{color:var(--lh-danger)}
.lh-button:disabled{cursor:wait;opacity:.55}
.lh-button[hidden],.lh-actions[hidden]{display:none}
.lh-submit{min-width:176px;min-height:46px}
.lh-verification-row{min-height:20px;display:flex;align-items:center;justify-content:space-between;gap:12px;font-size:9px}
.lh-verification{min-width:0;overflow:hidden;color:var(--lh-success)}
.lh-verification-row a{flex-shrink:0;color:var(--lh-muted);font-weight:600}
.lh-verification-row a:hover{color:var(--lh-primary)}
.lh-start>.lh-notice{grid-column:1/-1;margin-top:-8px}
.lh-demo-coach{position:fixed;right:20px;bottom:20px;z-index:3;width:min(360px,calc(100vw - 40px));padding:13px 14px;border:1px solid color-mix(in oklab,var(--lh-secondary) 65%,var(--lh-border));background:var(--lh-text);color:var(--lh-surface);box-shadow:0 16px 42px rgba(20,24,31,.24);font-family:var(--lh-font);font-size:11px;line-height:1.55;opacity:0;pointer-events:none;transform:translateY(6px);transition:opacity .16s cubic-bezier(.23,1,.32,1),transform .16s cubic-bezier(.23,1,.32,1)}
.lh-demo-coach[data-open="true"]{opacity:1;transform:none}
.lh-demo-coach strong{display:block;margin-bottom:4px;color:var(--lh-secondary);font-size:9px;letter-spacing:.12em;text-transform:uppercase}
.lh-notice{margin-top:10px;padding:9px 10px;border:1px solid var(--lh-border);background:var(--lh-surface-2);font-size:11px}
.lh-notice[data-tone="attention"]{border-color:color-mix(in oklab,var(--lh-danger) 35%,var(--lh-border));color:var(--lh-danger)}
.lh-session-head{display:flex;align-items:flex-start;justify-content:space-between;gap:16px;margin-bottom:14px}
.lh-spine{display:grid;grid-template-columns:minmax(0,1fr) 48px minmax(0,1fr);border:1px solid var(--lh-border)}
.lh-tray{padding:16px;background:color-mix(in oklab,var(--lh-primary) 7%,transparent)}
.lh-tray:last-child{background:color-mix(in oklab,var(--lh-secondary) 8%,transparent)}
.lh-tray-label{display:flex;align-items:center;justify-content:space-between;gap:8px;padding-bottom:9px;border-bottom:1px solid var(--lh-border);font-size:9px;font-weight:700;letter-spacing:.1em;text-transform:uppercase}
.lh-tray-total{margin:12px 0 8px;font-size:24px;font-weight:700;letter-spacing:-.05em;font-variant-numeric:tabular-nums}
.lh-tray-row{display:flex;justify-content:space-between;gap:12px;padding:7px 0;border-top:1px solid color-mix(in oklab,var(--lh-border) 65%,transparent);font-size:10px}
.lh-center{display:grid;grid-template-rows:1fr auto 1fr;place-items:center;background:var(--lh-text);color:var(--lh-surface)}
.lh-center span{width:1px;height:100%;background:color-mix(in oklab,var(--lh-surface) 30%,transparent)}
.lh-center b{display:grid;place-items:center;width:28px;height:28px;border:1px solid color-mix(in oklab,var(--lh-surface) 38%,transparent);border-radius:50%;font-size:11px}
.lh-handoff{display:grid;grid-template-columns:minmax(0,1fr) auto;align-items:center;gap:16px;margin-top:14px;padding:16px;border:1px solid color-mix(in oklab,var(--lh-success) 34%,var(--lh-border));background:color-mix(in oklab,var(--lh-success) 6%,var(--lh-surface))}
.lh-handoff-label{margin:0 0 5px;color:var(--lh-success);font-size:9px;font-weight:700;letter-spacing:.14em;text-transform:uppercase}
.lh-handoff h2{margin:0;font-size:14px}
.lh-handoff p{margin:6px 0 0;color:var(--lh-muted);font-size:10px}
.lh-handoff code{display:block;margin-top:8px;color:var(--lh-muted);font-size:9px;overflow-wrap:anywhere}
.lh-actions{display:flex;justify-content:flex-end;gap:8px;flex-wrap:wrap;margin-top:12px}
.lh-actions .lh-button[data-kind="primary"]{min-width:180px}
.lh-draft{margin-top:14px;padding:16px;border:1px solid var(--lh-border);background:var(--lh-surface-2)}
.lh-draft h2{margin:0 0 3px;font-size:15px}
.lh-draft>p{margin:0 0 12px;color:var(--lh-muted);font-size:10px}
.lh-draft-row{display:grid;grid-template-columns:28px minmax(0,1fr) 94px 156px;align-items:start;gap:9px;padding:9px 0;border-top:1px solid var(--lh-border)}
.lh-draft-row strong,.lh-draft-row small{display:block}
.lh-draft-row small{margin-top:2px;color:var(--lh-muted);font-size:9px}
.lh-draft-row>div:nth-child(2){padding-top:15px}
.lh-check{width:18px;height:18px;margin-top:25px;accent-color:var(--lh-primary)}
.lh-draft-control span{display:block;margin-bottom:3px;color:var(--lh-muted);font-size:8px;letter-spacing:.08em;text-transform:uppercase}
.lh-number{width:100%;min-height:38px;border:1px solid var(--lh-border);border-radius:var(--lh-radius);padding:6px 7px;background:var(--lh-surface);color:var(--lh-text);font:inherit;font-variant-numeric:tabular-nums}
.lh-draft-reference{display:flex;align-items:center;justify-content:space-between;gap:6px;margin-top:4px}
.lh-draft-reference small{min-width:0;margin:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.lh-reset{all:unset;box-sizing:border-box;cursor:pointer;color:var(--lh-primary);font-size:9px;font-weight:700}
.lh-reset:hover{text-decoration:underline}
.lh-reset[hidden]{display:none}
.lh-draft-total{display:flex;align-items:center;justify-content:space-between;gap:16px;margin-top:12px;padding-top:12px;border-top:1px solid var(--lh-border)}
.lh-draft-total span{color:var(--lh-muted);font-size:9px;letter-spacing:.1em;text-transform:uppercase}
.lh-draft-total strong{font-size:20px;font-variant-numeric:tabular-nums}
.lh-history{margin-top:14px;border-top:1px solid var(--lh-border)}
.lh-history summary{cursor:pointer;padding:11px 0;color:var(--lh-muted);font-size:10px}
.lh-history ol{margin:0;padding:0;list-style:none}
.lh-history li{display:flex;justify-content:space-between;gap:12px;padding:8px 0;border-top:1px solid var(--lh-border);font-size:10px}
.lh-button:active{transform:scale(.97)}
.lh-button:focus-visible,.lh-close:focus-visible,.lh-input:focus-visible,.lh-number:focus-visible,.lh-check:focus-visible,.lh-reset:focus-visible{outline:2px solid var(--lh-primary);outline-offset:2px}
@media(min-width:701px) and (max-height:680px){.lh-panel{width:min(960px,calc(100vw - 32px))}.lh-body{padding:18px 20px 20px}.lh-heading{font-size:26px}.lh-lede{margin-top:5px;font-size:11px}.lh-entry{grid-template-columns:minmax(0,1.45fr) minmax(290px,.75fr);gap:14px;margin-top:14px;align-items:start}.lh-summary{padding:13px 16px}.lh-total{font-size:30px}.lh-scope-group{padding:0 14px}.lh-scope-heading{padding:9px 0 6px}.lh-item{gap:14px;padding:8px 0}.lh-item strong{font-size:12px}.lh-item small{font-size:9px}.lh-item-value{font-size:12px}.lh-entry-meta{padding:8px 14px}.lh-start{grid-template-columns:1fr;gap:14px;padding:18px}.lh-start h2{font-size:17px}.lh-email-row{grid-template-columns:1fr}.lh-submit{width:100%}}
@media(max-width:700px){.lh-panel{inset:8px;width:auto;max-height:none;transform:translateY(8px)}.lh-panel[data-open="true"]{transform:none}.lh-body{padding:18px 16px 20px}.lh-entry-meta{display:block}.lh-entry-meta a{display:block;margin-top:5px}.lh-start{grid-template-columns:1fr;gap:16px;padding:16px}.lh-start-copy p{max-width:none}.lh-spine{grid-template-columns:1fr;grid-template-rows:auto 36px auto}.lh-center{grid-template-rows:none;grid-template-columns:1fr auto 1fr}.lh-center span{width:100%;height:1px}.lh-handoff{grid-template-columns:1fr}.lh-handoff .lh-button{width:100%}.lh-draft-row{grid-template-columns:26px minmax(0,1fr) 74px}.lh-draft-row .lh-draft-control:last-child{grid-column:2/4}.lh-session-head{display:block}.lh-session-head .lh-badge{display:inline-block;margin-top:8px}.lh-actions{display:grid}.lh-actions .lh-button{width:100%}.lh-demo-coach{right:12px;bottom:12px;width:calc(100vw - 24px)}}
@media(max-width:480px){.lh-summary{align-items:flex-start;padding:16px}.lh-summary-note{padding-top:3px}.lh-total{font-size:30px}.lh-scope-group{padding:0 16px}.lh-item{gap:12px}.lh-item small{font-size:10px}.lh-entry-meta{padding:10px 16px}.lh-email-row{grid-template-columns:1fr}.lh-submit{width:100%}}
@media(prefers-reduced-motion:reduce){.lh-panel,.lh-backdrop{transition:none}}`;

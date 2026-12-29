/**
 * Screen translator: shows the interface and the ECU definition's own texts
 * (menus, tables, settings, help) in another language.
 *
 * Most components and every ECU .ini carry plain English. Instead of a key per
 * string, the English text itself is the key: a text is looked up whole, then
 * sentence by sentence, with standalone numbers taken out ({n}). A sentence
 * that is not in the dictionary stays English.
 *
 * Only what is DRAWN changes: text nodes, a few attributes, canvas text and
 * message boxes. Form values, option values, tune files and everything sent to
 * the ECU are never touched.
 */

export type ScreenDictionary = Record<string, string>;

const NUMBER = /(?<![\w.])[-+]?\d+(?:\.\d+)?(?!\w|\.\d)/g;
const SENTENCE = /(?<=[.!?;:])(\s+)(?=[A-Z0-9'"(!])/;
const LETTERS = /[A-Za-z]{2}/;
/** A live value's name with its unit, and a value with its unit. */
const WITH_UNIT = /^(.+?)( \(raw block\))? \(([^()]{1,8})\)$/;
const VALUE_UNIT = /^(--|[-+]?\d+(?:\.\d+)?) ([A-Za-z%/]{1,8})$/;
const ATTRIBUTES = ['title', 'placeholder', 'aria-label', 'alt', 'label'];
const SKIP = 'script,style,textarea,code,pre,[contenteditable="true"],[data-no-translate]';
const CACHE_LIMIT = 8000;

/** The dictionary key of a sentence: marks and spacing normalised, numbers out. */
export function screenKey(text: string): string {
  return text.replace(/\s+/g, ' ').trim().replace(/^[#!]+\s*/, '').replace(NUMBER, '{n}');
}

export class ScreenTranslator {
  private readonly cache = new Map<string, string>();
  private readonly patterns: { test: RegExp; out: string }[] = [];
  private readonly exact = new Map<string, string>();
  private readonly texts = new WeakMap<Text, { en: string; shown: string }>();
  private readonly attrs = new WeakMap<Element, Map<string, { en: string; shown: string }>>();
  private observer: MutationObserver | null = null;
  private undo: (() => void)[] = [];

  constructor(dictionary: ScreenDictionary) {
    for (const [en, out] of Object.entries(dictionary)) {
      if (en.includes('{s}')) {
        const source = en
          .split(/(\{s\}|\{n\})/)
          .map((p) => (p === '{s}' ? '(.+?)' : p === '{n}' ? '([-+]?\\d+(?:\\.\\d+)?)' : p.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')))
          .join('');
        this.patterns.push({ test: new RegExp(`^${source}$`), out });
      } else {
        this.exact.set(en, out);
      }
    }
  }

  /** The text as it should be shown; the same string when nothing is known. */
  translate(text: string): string {
    if (!LETTERS.test(text)) return text;
    const known = this.cache.get(text);
    if (known !== undefined) return known;
    const lead = /^\s*/.exec(text)![0];
    const tail = lead.length === text.length ? '' : /\s*$/.exec(text)![0];
    const body = text.slice(lead.length, text.length - tail.length);
    const out = lead + (this.sentence(body) ?? this.sentences(body)) + tail;
    if (this.cache.size >= CACHE_LIMIT) this.cache.clear();
    this.cache.set(text, out);
    return out;
  }

  private sentences(body: string): string {
    const parts = body.split(SENTENCE);
    if (parts.length === 1) return body;
    return parts.map((p, i) => (i % 2 ? p : this.sentence(p) ?? p)).join('');
  }

  private sentence(body: string): string | null {
    const out = this.exact.get(screenKey(body));
    if (out !== undefined) {
      const numbers = body.match(NUMBER) ?? [];
      let i = 0;
      return out.replace(/\{n\}/g, () => numbers[i++] ?? '');
    }
    const flat = body.replace(/\s+/g, ' ').trim();
    const joined = this.withUnit(flat);
    if (joined) return joined;
    for (const p of this.patterns) {
      const m = p.test.exec(flat);
      if (m) {
        let i = 1;
        return p.out.replace(/\{[sn]\}/g, () => this.translate(m[i++] ?? ''));
      }
    }
    return null;
  }

  /** "Coolant temp (C)", "Battery (raw block) (V)", "-- rpm": the app joins these itself. */
  private withUnit(flat: string): string | null {
    const value = VALUE_UNIT.exec(flat);
    if (value) {
      const unit = this.exact.get(value[2]);
      return unit === undefined ? null : `${value[1]} ${unit}`;
    }
    const m = WITH_UNIT.exec(flat);
    const name = m && this.sentence(m[1]);
    if (!m || !name) return null;
    const raw = m[2] ? ` (${this.exact.get('raw block') ?? 'raw block'})` : '';
    return `${name}${raw} (${this.exact.get(m[3]) ?? m[3]})`;
  }

  start(root: HTMLElement = document.body): void {
    if (this.observer) return;
    this.walk(root);
    this.observer = new MutationObserver((list) => {
      for (const m of list) {
        if (m.type === 'childList') m.addedNodes.forEach((n) => this.walk(n));
        else if (m.type === 'characterData') this.showText(m.target as Text);
        else if (m.attributeName) this.showAttribute(m.target as Element, m.attributeName);
      }
    });
    this.observer.observe(root, {
      childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ATTRIBUTES,
    });
    this.wrapCanvas();
    this.wrapMessageBoxes();
  }

  /** Back to English: every changed text and attribute gets its original. */
  stop(root: HTMLElement = document.body): void {
    this.observer?.disconnect();
    this.observer = null;
    this.undo.forEach((f) => f());
    this.undo = [];
    const nodes = document.createTreeWalker(root, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT);
    for (let n: Node | null = root; n; n = nodes.nextNode()) {
      if (n.nodeType === Node.TEXT_NODE) {
        const t = this.texts.get(n as Text);
        if (t && (n as Text).data === t.shown) (n as Text).data = t.en;
        this.texts.delete(n as Text);
      } else {
        const e = n as Element;
        this.attrs.get(e)?.forEach((a, name) => {
          if (e.getAttribute(name) === a.shown) e.setAttribute(name, a.en);
        });
        this.attrs.delete(e);
      }
    }
  }

  private walk(node: Node): void {
    if (node.nodeType === Node.TEXT_NODE) {
      this.showText(node as Text);
      return;
    }
    if (node.nodeType !== Node.ELEMENT_NODE) return;
    const nodes = document.createTreeWalker(node, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT);
    for (let n: Node | null = node; n; n = nodes.nextNode()) {
      if (n.nodeType === Node.TEXT_NODE) this.showText(n as Text);
      else for (const a of ATTRIBUTES) this.showAttribute(n as Element, a);
    }
  }

  private showText(node: Text): void {
    const last = this.texts.get(node);
    if (last && node.data === last.shown) return;
    if (!LETTERS.test(node.data) || !node.parentElement || node.parentElement.closest(SKIP)) return;
    const en = node.data;
    const shown = this.translate(en);
    if (shown === en) {
      this.texts.delete(node);
      return;
    }
    const option = node.parentElement.closest('option');
    if (option && !option.hasAttribute('value')) option.setAttribute('value', option.value);
    this.texts.set(node, { en, shown });
    node.data = shown;
  }

  private showAttribute(el: Element, name: string): void {
    const en = el.getAttribute(name);
    if (!en || !LETTERS.test(en)) return;
    const mine = this.attrs.get(el);
    if (mine?.get(name)?.shown === en) return;
    if (el.closest('[data-no-translate]')) return;
    const shown = this.translate(en);
    if (shown === en) {
      mine?.delete(name);
      return;
    }
    const map = mine ?? new Map<string, { en: string; shown: string }>();
    map.set(name, { en, shown });
    this.attrs.set(el, map);
    el.setAttribute(name, shown);
  }

  private wrapCanvas(): void {
    if (typeof CanvasRenderingContext2D === 'undefined') return;
    const proto = CanvasRenderingContext2D.prototype;
    const { fillText, strokeText, measureText } = proto;
    const say = (s: string) => this.translate(String(s));
    proto.fillText = function (this: CanvasRenderingContext2D, s: string, x: number, y: number, w?: number) {
      if (w === undefined) fillText.call(this, say(s), x, y);
      else fillText.call(this, say(s), x, y, w);
    };
    proto.strokeText = function (this: CanvasRenderingContext2D, s: string, x: number, y: number, w?: number) {
      if (w === undefined) strokeText.call(this, say(s), x, y);
      else strokeText.call(this, say(s), x, y, w);
    };
    proto.measureText = function (this: CanvasRenderingContext2D, s: string) {
      return measureText.call(this, say(s));
    };
    this.undo.push(() => Object.assign(proto, { fillText, strokeText, measureText }));
  }

  private wrapMessageBoxes(): void {
    const { alert, confirm, prompt } = window;
    window.alert = (m?: unknown) => alert.call(window, this.translate(String(m ?? '')));
    window.confirm = (m?: string) => confirm.call(window, this.translate(m ?? ''));
    window.prompt = (m?: string, d?: string) => prompt.call(window, this.translate(m ?? ''), d);
    this.undo.push(() => Object.assign(window, { alert, confirm, prompt }));
  }
}

let active: ScreenTranslator | null = null;
let wanted = '';

/** The text as the screen shows it in the present language. */
export function screenText(text: string): string {
  return active ? active.translate(text) : text;
}

/** Search: does the English text, or the text shown for it, contain the (lower-case) query? */
export function matchesShown(text: string, lowerQuery: string): boolean {
  if (text.toLowerCase().includes(lowerQuery)) return true;
  return active !== null && screenText(text).toLowerCase().includes(lowerQuery);
}

/** Languages with a screen dictionary, loaded only when chosen. */
const DICTIONARIES: Record<string, () => Promise<{ default: ScreenDictionary }>> = {
  ru: () => import('./locales/ru/screen.json'),
};

/** Follow the interface language; English and languages without a dictionary switch it off. */
export async function setScreenLanguage(language: string): Promise<void> {
  if (language === wanted) return;
  wanted = language;
  active?.stop();
  active = null;
  const load = DICTIONARIES[language];
  if (!load) return;
  const dictionary = (await load()).default;
  if (wanted !== language) return;
  active = new ScreenTranslator(dictionary);
  active.start();
}

import { afterEach, describe, expect, it } from 'vitest';
import { ScreenTranslator, screenKey, matchesShown, setScreenLanguage } from '../screenTranslator';
import ru from '../locales/ru/screen.json';

const placeholders = (s: string) => s.match(/\{[ns]\}/g) ?? [];
/** MutationObserver callbacks run as microtasks. */
const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

describe('screen dictionary (ru)', () => {
  it('keeps every number and variable, in the same order', () => {
    const wrong = Object.entries(ru).filter(([en, out]) => placeholders(en).join() !== placeholders(out).join());
    expect(wrong).toEqual([]);
  });

  it('uses the keys the translator looks up', () => {
    const wrong = Object.keys(ru).filter((en) => !en.includes('{s}') && screenKey(en) !== en);
    expect(wrong).toEqual([]);
  });
});

describe('ScreenTranslator', () => {
  let t: ScreenTranslator | null = null;
  const start = (html: string) => {
    document.body.innerHTML = html;
    t = new ScreenTranslator(ru);
    t.start();
  };
  afterEach(() => {
    t?.stop();
    t = null;
    document.body.innerHTML = '';
  });

  it('translates whole texts, sentences, numbers and variables', () => {
    t = new ScreenTranslator(ru);
    expect(t.translate('Boost valve frequency')).toBe('Частота клапана наддува');
    expect(t.translate('  Cancel ')).toBe('  Отмена ');
    expect(t.translate('Range 0 to 7000 rpm.')).toBe('Диапазон от 0 до 7000 об/мин.');
    expect(t.translate('Engine stopped. Something nobody translated.')).toBe('Двигатель остановлен. Something nobody translated.');
    expect(t.translate('Off, On. Takes effect after Burn and an ECU restart (ignition off and on).')).toMatch(/^Выкл, Вкл\. Вступает/);
    expect(t.translate('Auto-connected to ECU on COM3')).toBe('Автоматически подключено к ЭБУ на COM3');
    expect(t.translate('1234.5')).toBe('1234.5');
    expect(t.translate('Coolant temp (C)')).toBe('Температура ОЖ (C)');
    expect(t.translate('Battery (raw block) (V)')).toBe('Батарея (из блока данных) (В)');
    expect(t.translate('-- rpm')).toBe('-- об/мин');
    expect(t.translate('850 rpm')).toBe('850 об/мин');
    expect(t.translate('My own channel (V)')).toBe('My own channel (V)');
    expect(t.translate('My own project')).toBe('My own project');
  });

  it('shows new and changed text translated and goes back to English', async () => {
    start('<p id="a">Cancel</p><button title="Save"></button>');
    expect(document.getElementById('a')!.textContent).toBe('Отмена');
    expect(document.querySelector('button')!.title).toBe('Сохранить');
    document.getElementById('a')!.firstChild!.nodeValue = 'Close';
    const p = document.createElement('p');
    p.textContent = 'Delete';
    document.body.append(p);
    await settle();
    expect(document.getElementById('a')!.textContent).toBe('Закрыть');
    expect(p.textContent).toBe('Удалить');
    t!.stop();
    expect(document.getElementById('a')!.textContent).toBe('Close');
    expect(p.textContent).toBe('Delete');
    expect(document.querySelector('button')!.title).toBe('Save');
  });

  it('never changes the value of a choice or a field', () => {
    start(
      '<select id="s"><option value="1">Off</option><option value="2" selected>Sequential</option></select>' +
        '<select id="bare"><option>Off</option><option selected>Sequential</option></select>' +
        '<input id="i" value="Cancel"><textarea id="x">Cancel</textarea>',
    );
    const select = document.getElementById('s') as HTMLSelectElement;
    const bare = document.getElementById('bare') as HTMLSelectElement;
    expect(select.selectedOptions[0].textContent).toBe('Последовательный');
    expect(select.value).toBe('2');
    expect(bare.selectedOptions[0].textContent).toBe('Последовательный');
    expect(bare.value).toBe('Sequential');
    expect((document.getElementById('i') as HTMLInputElement).value).toBe('Cancel');
    expect((document.getElementById('x') as HTMLTextAreaElement).value).toBe('Cancel');
  });

  it('search finds a text in English and as shown', async () => {
    expect(matchesShown('Boost valve frequency', 'частота')).toBe(false);
    await setScreenLanguage('ru');
    expect(matchesShown('Boost valve frequency', 'частота')).toBe(true);
    expect(matchesShown('Boost valve frequency', 'boost')).toBe(true);
    expect(matchesShown('Boost valve frequency', 'масло')).toBe(false);
    await setScreenLanguage('en');
    expect(matchesShown('Boost valve frequency', 'частота')).toBe(false);
  });
});

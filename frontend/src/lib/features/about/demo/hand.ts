/** Moves the pointer, clicks and types in the frame of the demo. The clicks are real clicks on the real buttons. */
export class Hand {
  playing = false;
  readonly #pointer: HTMLElement;

  constructor(pointer: HTMLElement) {
    this.#pointer = pointer;
    pointer.popover = 'manual';
  }

  rest() {
    this.#pointer.hidePopover();
  }

  /** Counts only while the demo plays. */
  async wait(ms: number) {
    for (let left = ms; left > 0;) {
      const from = performance.now();
      await new Promise((done) => setTimeout(done, Math.min(left, 40)));
      if (this.playing) left -= performance.now() - from;
    }
  }

  /** The first of these that is on the page and has a size. It can come a moment later. */
  async find(selector: string, text?: string): Promise<HTMLElement> {
    for (let tries = 0; tries < 120; tries++) {
      const found = this.see(selector, text);
      if (found) return found;
      await this.wait(40);
    }
    throw new Error(`The demo did not find ${selector} ${text ?? ''}`);
  }

  see(selector: string, text?: string) {
    return [...document.querySelectorAll<HTMLElement>(selector)].find(
      (el) =>
        el.getClientRects().length > 0 &&
        (!text || (el.ariaLabel ?? el.textContent).includes(text)),
    );
  }

  async #moveTo(el: HTMLElement) {
    const { left, top, width, height } = el.getBoundingClientRect();
    // On a wide row the middle is empty.
    const x = left + Math.min(width / 2, 90);
    const y = top + height / 2;
    // Shown again, so it lies over a menu that opened after it.
    if (this.#pointer.matches(':popover-open')) this.#pointer.hidePopover();
    this.#pointer.showPopover();
    this.#pointer.getBoundingClientRect();
    this.#pointer.style.translate = `${x}px ${y}px`;
    await this.wait(620);
  }

  /** The list of posts can draw a post again while the demo stands still, so an old one is looked up again. */
  async #reach(selector: string, text?: string) {
    let el: HTMLElement;
    do {
      el = await this.find(selector, text);
      await this.#toView(el);
      await this.#moveTo(el);
    } while (!el.isConnected);
    return el;
  }

  async click(selector: string, text?: string) {
    const el = await this.#reach(selector, text);
    this.#pointer.toggleAttribute('data-down', true);
    await this.wait(140);
    this.#pointer.removeAttribute('data-down');
    el.click();
    await this.wait(260);
  }

  /** Goes on behind what is in the field already, or writes over it. */
  async type(selector: string, text: string, isNew = false) {
    const field = (await this.#reach(selector)) as HTMLTextAreaElement;
    const before = isNew ? '' : field.value;
    for (let end = 2; end <= text.length + 1; end += 2) {
      field.value = before + text.slice(0, end);
      field.dispatchEvent(new Event('input', { bubbles: true }));
      await this.wait(40);
    }
    await this.wait(200);
  }

  /** Takes a person from the list under an @. That list listens to the press, not to the click. */
  async pick(name: string) {
    const option = await this.find('[role="option"]', name);
    await this.#moveTo(option);
    option.dispatchEvent(new MouseEvent('mousedown', { bubbles: true, cancelable: true }));
    await this.wait(260);
  }

  /** A list or a date: the value is there at once, the way the picker of the browser does it. */
  async choose(selector: string, value: string) {
    const field = (await this.#reach(selector)) as HTMLSelectElement | HTMLInputElement;
    field.value = value;
    for (const kind of ['input', 'change']) field.dispatchEvent(new Event(kind, { bubbles: true }));
    await this.wait(260);
  }

  async press(selector: string, key: string) {
    const field = await this.find(selector);
    field.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }));
    await this.wait(300);
  }

  /** The button would open the files of the visitor, so it is not pressed. The file goes to its field. */
  async attach(button: string, text: string, file: File) {
    const el = await this.#reach(button, text);
    const field = el.parentElement!.querySelector<HTMLInputElement>('input[type="file"]')!;
    const files = new DataTransfer();
    files.items.add(file);
    field.files = files.files;
    field.dispatchEvent(new Event('change', { bubbles: true }));
    await this.wait(500);
  }

  async #toView(el: HTMLElement) {
    const side = el.closest('.board, .tabs, .feed-links');
    if (side) {
      const over = el.getBoundingClientRect().right - side.getBoundingClientRect().right;
      for (let left = over + 12; left > 0 && over > 0; left -= 40) {
        side.scrollLeft += Math.min(left, 40);
        await this.wait(30);
      }
    }
    let box = el.parentElement;
    while (box && !(box.scrollHeight > box.clientHeight + 1 && /auto|scroll/.test(getComputedStyle(box).overflowY)))
      box = box.parentElement;
    const { top, bottom } = el.getBoundingClientRect();
    if (box && box !== document.documentElement && box !== document.body) {
      const around = box.getBoundingClientRect();
      if (bottom > around.bottom - 20) await this.scroll(bottom - around.bottom + 80, box);
      else if (top < around.top + 10) await this.scroll(top - around.top - 60, box);
      return;
    }
    // The bar at the bottom and the one at the top cover a part of the page.
    const low = window.innerHeight - 90;
    if (el.closest('dialog, .dialog, .menu, [popover]')) return;
    if (bottom > low) await this.scroll(bottom - low + 60);
    else if (top < 60 && window.scrollY > 0) await this.scroll(top - 90);
  }

  /** The newest post of the feed is at the top. */
  toTop = () => this.scroll(-window.scrollY);

  async scroll(by: number, box: Element = document.scrollingElement!) {
    const from = box.scrollTop;
    const steps = 16;
    for (let i = 1; i <= steps; i++) {
      const part = i / steps;
      box.scrollTop = from + by * part * (2 - part);
      await this.wait(40);
    }
  }
}

export class CustomSelect {
  private wrapper: HTMLDivElement;
  private trigger: HTMLDivElement;
  private dropdown: HTMLDivElement;
  private chevron: HTMLSpanElement;
  private isOpen: boolean = false;

  constructor(private select: HTMLSelectElement) {
    select.style.display = 'none';

    this.wrapper = document.createElement('div');
    this.wrapper.className = 'custom-select';

    this.trigger = document.createElement('div');
    this.trigger.className = 'cs-trigger';

    const label = document.createElement('span');
    label.className = 'cs-label';
    this.trigger.appendChild(label);

    this.chevron = document.createElement('span');
    this.chevron.className = 'cs-chevron';
    this.chevron.textContent = '▾';
    this.trigger.appendChild(this.chevron);

    this.wrapper.appendChild(this.trigger);

    this.dropdown = document.createElement('div');
    this.dropdown.className = 'cs-dropdown';
    this.wrapper.appendChild(this.dropdown);

    select.parentNode!.insertBefore(this.wrapper, select.nextSibling);

    this.trigger.addEventListener('click', (e) => {
      e.stopPropagation();
      this.toggle();
    });

    this.wrapper.addEventListener('click', (e) => e.stopPropagation());

    document.addEventListener('click', () => this.close());

    this.refresh();
  }

  public refresh() {
    const selected = this.select.options[this.select.selectedIndex];
    CustomSelect.fill(this.trigger.querySelector('.cs-label')!, selected);

    this.dropdown.innerHTML = '';

    for (let i = 0; i < this.select.options.length; i++) {
      const opt = this.select.options[i]!;
      const item = document.createElement('div');
      item.className = 'cs-option';
      if (i === this.select.selectedIndex) item.classList.add('selected');
      CustomSelect.fill(item, opt);
      item.dataset.value = opt.value;

      item.addEventListener('click', (e) => {
        e.stopPropagation();
        this.select.value = opt.value;
        this.select.dispatchEvent(new Event('change'));
        this.close();
        this.refresh();
      });

      this.dropdown.appendChild(item);
    }
  }

  private static fill(el: Element, opt: HTMLOptionElement | undefined) {
    el.replaceChildren();
    if (!opt) return;
    if (opt.dataset.icon) {
      const icon = document.createElement('img');
      icon.className = 'cs-icon';
      icon.src = opt.dataset.icon;
      icon.alt = '';
      el.appendChild(icon);
    }
    el.append(opt.textContent || '');
  }

  private toggle() {
    if (this.isOpen) this.close();
    else this.open();
  }

  private open() {
    document.querySelectorAll('.custom-select.open').forEach((el) => {
      el.classList.remove('open');
    });
    this.isOpen = true;
    this.wrapper.classList.add('open');
  }

  private close() {
    this.isOpen = false;
    this.wrapper.classList.remove('open');
  }
}

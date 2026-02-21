export type ErrorType =
  | 'InvalidPacket'
  | 'UnknownPacket'
  | 'NoWorldBounds'
  | 'NoRenderDefs'
  | 'NoRenderDefs'
  | 'NoRenderDefs'
  | 'NoRenderDefs'
  | 'NoRenderDefs'
  | 'NoRenderDefs'
  | 'NoRenderDefs';

export type GameError = {type: ErrorType; message?: string | null};
export const Err = {
  Protocol: {
    InvalidPacket: (message: string): GameError => ({type: 'InvalidPacket', message}),
    UnknownPacket: (): GameError => ({type: 'UnknownPacket'}),
  },
  Render: {
    NoWorldBounds: (): GameError => ({type: 'NoWorldBounds'}),
    NoRenderRefs: (): GameError => ({type: 'NoRenderDefs'}),
  },
};

export function unwrap<T>(v: T | null | undefined, err: () => GameError): T {
  if (v == null) throw err();
  return v;
}

export class Deferred<T> {
  private value: T | null | undefined;

  constructor(
    initialValue: T | null | undefined,
    private err: () => GameError
  ) {
    this.value = initialValue;
  }

  public get(): T {
    return unwrap(this.value, this.err);
  }

  public set(v: T): void {
    this.value = v;
  }
}

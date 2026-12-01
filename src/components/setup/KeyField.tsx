/** A chave do relógio digitada à mão. */
export function KeyField({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  return (
    <>
      <label htmlFor="key">Ou cole a chave (32 caracteres hexadecimais)</label>
      <input
        id="key"
        type="password"
        autoComplete="off"
        spellCheck={false}
        placeholder="0x0123456789abcdef0123456789abcdef"
        value={value}
        onChange={(e) => onChange(e.target.value)}
      />
    </>
  );
}

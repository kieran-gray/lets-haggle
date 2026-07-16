export default function StageHeader({
  eyebrow,
  title,
}: {
  eyebrow: string;
  title: string;
}) {
  return (
    <header className="border-base-300 border-b px-5 py-6 sm:px-7 sm:py-7">
      <p className="text-primary font-mono text-[10px] font-semibold tracking-[0.16em] uppercase">
        {eyebrow}
      </p>
      <h2 className="mt-2 text-xl font-semibold tracking-tight text-balance">
        {title}
      </h2>
    </header>
  );
}

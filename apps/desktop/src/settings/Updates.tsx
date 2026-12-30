import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { askUpdate, type Update, type UpdateRequest } from "../api";
import { type Texts, useTexts } from "../texts";

const UPDATE = ["update"];
/** 自動で見つけたことと、頼んだことの終わりを、見に行く間隔 */
const [WAITING, WORKING] = [2000, 300];

const failureText = (reason: NonNullable<Update["failure"]>, { update }: Texts) => {
  switch (reason) {
    case "check-failed":
      return update.checkFailed;
    case "misplaced":
      return `${update.failed}\n${update.misplaced}`;
    case "busy":
      return `${update.failed}\n${update.busy}`;
    default:
      return update.failed;
  }
};

interface Props {
  version: string;
  /** 自動で確認するか */
  checks: boolean;
  onChange: (checks: boolean) => void;
}

export function Updates({ version, checks, onChange }: Props) {
  const texts = useTexts();
  const client = useQueryClient();
  const { data: update } = useQuery({
    queryKey: UPDATE,
    queryFn: () => askUpdate({ type: "update" }),
    staleTime: 0,
    refetchInterval: ({ state }) => (state.data?.phase === "idle" ? WAITING : WORKING),
  });
  const { mutate, isPending, variables } = useMutation<Update, Error, UpdateRequest>({
    mutationFn: askUpdate,
    onMutate: () => client.cancelQueries({ queryKey: UPDATE }),
    onSuccess: (next) => client.setQueryData(UPDATE, next),
  });
  if (!update) return null;

  const asked = isPending ? variables.type : null;
  const isInstalling = update.phase === "installing" || asked === "install-update";
  const isChecking = update.phase === "checking" || asked === "check-update";
  const { offer, isLatest, failure } = update;
  const working = isInstalling
    ? texts.update.installing
    : isChecking
      ? texts.update.checking
      : null;
  const found = offer
    ? texts.update.found.replace("{version}", offer)
    : isLatest && texts.update.latest;

  return (
    <section aria-labelledby="update-title">
      <h2 id="update-title">{texts.update.title}</h2>
      <span className="name">{texts.update.version.replace("{version}", version)}</span>
      {update.isSupported && (
        <>
          <button
            type="button"
            disabled={working !== null}
            onClick={() => mutate({ type: offer ? "install-update" : "check-update" })}
          >
            {working ?? (offer ? texts.update.install : texts.update.check)}
          </button>
          {!working && failure && (
            <p className="note" role="alert">
              {failureText(failure, texts)}
            </p>
          )}
          {!working && !failure && found && <output className="hint">{found}</output>}
          <label className="check">
            <input
              type="checkbox"
              checked={checks}
              onChange={(event) => onChange(event.target.checked)}
            />
            {texts.update.auto}
          </label>
        </>
      )}
    </section>
  );
}

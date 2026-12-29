// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { keyOf, useSlow } from "../../backend/answer";
import { readModel } from "../../backend/backend";
import { t } from "../../i18n";
import { Notice } from "../../parts/notice";
import { Loaded } from "../loaded";
import { PreviewSkeleton } from "../skeleton";
import { Unavailable } from "../unavailable";
import { Model } from "./model";
import { usePartners } from "./partners";

/** An animation, played on the nearest model that it fits. The last one stays until the next is there or that takes long. */
export function AnimationView({ session, file }) {
  const { of, pending, error, none, chosen, picker } = usePartners(session, file, t("Model"));
  const slow = useSlow(pending);
  // A failure is of the last file until this one's answer is there.
  if (slow || (!of && (pending || !error))) return <PreviewSkeleton />;
  if (error) return <Unavailable fault={error} file={file} />;
  if (none)
    return (
      <Notice
        title={t("No model found for this animation")}
        hint={t("Folio looks in the animation’s folder and those around it.")}
      />
    );
  return (
    <Loaded session={session} file={chosen} load={readModel}>
      {(item, model) => (
        <Model key={keyOf(model.path)} session={session} item={item} file={model} animation={of} picker={picker} />
      )}
    </Loaded>
  );
}

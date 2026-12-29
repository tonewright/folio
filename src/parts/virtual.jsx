// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { keptAt, scrolledTo, shownRows } from "./window";
import "./virtual.css";

// Rows drawn beyond those that show, so that scrolling does not uncover blank ones.
const MORE = 6;

/**
 * A list that draws only the rows that show. Each of `count` rows is `height` pixels tall and holds `per` things, and
 * `children(i)` draws one.
 *
 * `head` stays above them and is `headHeight` pixels tall. The thing `reveal` is scrolled to whenever it changes. `onRange`
 * is called with the first and the last row drawn. `scroller` is a ref to the element that scrolls.
 */
export function Virtual({
  count,
  height,
  per = 1,
  head,
  headHeight = 0,
  reveal = -1,
  onRange,
  scroller,
  className = "",
  children,
  ...rest
}) {
  const own = useRef();
  const box = scroller ?? own;
  const [{ top, view }, setPlace] = useState({ top: 0, view: 0 });
  const list = { top, view, count, height, per };
  const before = useRef(list);
  const { total, speed, first, last, offset } = shownRows(list, MORE);

  useLayoutEffect(() => {
    const element = box.current;
    const measure = () => setPlace({ top: element.scrollTop, view: element.clientHeight - headHeight });
    measure();
    const watch = new ResizeObserver(measure);
    watch.observe(element);
    element.addEventListener("scroll", measure, { passive: true });
    return () => {
      watch.disconnect();
      element.removeEventListener("scroll", measure);
    };
  }, [headHeight]);
  useEffect(() => {
    if (speed === 1) return;
    // The wheel still passes as many rows as it does in a short list.
    const turn = (e) => {
      if (e.ctrlKey || !e.deltaY) return;
      e.preventDefault();
      box.current.scrollTop += e.deltaY / speed;
    };
    const element = box.current;
    element.addEventListener("wheel", turn, { passive: false });
    return () => element.removeEventListener("wheel", turn);
  }, [speed]);
  useLayoutEffect(() => {
    const from = before.current;
    if (from.view && (from.height !== height || from.per !== per)) box.current.scrollTop = keptAt(from, list);
  }, [height, per]);
  useLayoutEffect(() => {
    before.current = list;
  });
  useLayoutEffect(() => {
    if (reveal < 0 || !view) return;
    const element = box.current;
    element.scrollTop = scrolledTo({ ...list, top: element.scrollTop }, Math.floor(reveal / per));
  }, [reveal, view > 0]);
  useEffect(() => onRange?.(first, last), [first, last, onRange && count]);

  return (
    <div {...rest} ref={box} className={"virtual " + className}>
      {head}
      <div className="virtualRows" style={{ height: total }}>
        <div style={{ transform: `translateY(${offset}px)`, "--row": height + "px" }}>
          {Array.from({ length: Math.max(0, last - first) }, (_, i) => children(first + i))}
        </div>
      </div>
    </div>
  );
}

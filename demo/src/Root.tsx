import React from "react";
import { Composition } from "remotion";
import { ShelfDemo } from "./ShelfDemo";

export const RemotionRoot: React.FC = () => {
  return (
    <Composition
      id="ShelfDemo"
      component={ShelfDemo}
      durationInFrames={216}
      fps={24}
      width={960}
      height={640}
    />
  );
};

import React from "react";
import { Composition } from "remotion";
import { ShelfDemo } from "./ShelfDemo";

export const RemotionRoot: React.FC = () => {
  return (
    <Composition
      id="ShelfDemo"
      component={ShelfDemo}
      durationInFrames={300}
      fps={30}
      width={1080}
      height={640}
    />
  );
};

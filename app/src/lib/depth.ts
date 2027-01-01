/** How close to the camera the 3D views begin, in mm, for what is `distance` away. The further away, the less the depth buffer tells
 * apart if it has to begin right before the lens: from 6 m the picture 0.6 mm deep in the cover sank into the cover. */
export const nearest = (distance: number) => Math.max(distance / 30, 2);

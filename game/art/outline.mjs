// Bake one narrow rim per silhouette from the source alpha. Its thickness is
// independent of the complexity of the paths, limbs and interior outlines.
import { PNG } from 'pngjs';

const palettes = {
  richie: [[255,251,205], [255,184,109], [255,127,97]],
  iulia: [[231,255,243], [121,255,220], [101,210,252]],
  bunny: [[255,239,167], [255,114,139], [255,64,155]],
  moth: [[255,233,193], [255,104,136], [249,101,236]],
  wisp: [[255,255,177], [255,172,99], [255,59,95]],
};
export function outline(png,sheet) {
  if(!sheet?.frames.some(frame=>palettes[frame.name.split('-')[0]]))return png;
  const image = PNG.sync.read(png);
  const pixels = image.data;
  const original = Buffer.from(pixels);
  for(const {name,rect:[x,y,w,h]} of sheet.frames){
    const type=name.split('-')[0], colours=palettes[type];
    if(!colours) continue;
    const enemy=!['richie','iulia'].includes(type);
    // Maintain an equally fine silhouette when a family changes resolution.
    const r = Math.max(1,Math.round((enemy?1:.75)*w/sheet.logical[0]));
    const kernel=[];
    for(let j=-r;j<=r;j++) for(let i=-r;i<=r;i++){
      const strength=Math.min(1,r+.45-Math.hypot(i,j));
      if(strength>0)kernel.push([4*(j*image.width+i),strength,i,j]);
    }
    for(let j=1;j<h-1;j++){
      const blend=j/h*2;
      const k=Math.floor(blend);
      const tint=colours[k].map((v,d)=>v+(colours[k+1][d]-v)*(blend-k));
      for(let i=1;i<w-1;i++){
        const idx=4*((j+y)*image.width+x+i);
        const alpha=original[idx+3]/255;
        if(alpha>=1)continue;
        let mask=0;
        for(const [off,a,dx,dy] of kernel){
          if(i+dx<0 || i+dx>=w || j+dy<0 || j+dy>=h)continue;
          const sample = original[idx+off+3];
          if (sample) mask=Math.max(mask,sample*a);
          if(mask===255) break;
        }
        if(mask<=0) continue;
        const rim=mask/255*(1-alpha)*(enemy?1:.89);
        for(let d=0;d<3;d++){
          pixels[idx+d]=Math.round((original[idx+d]*alpha+tint[d]*rim)/(alpha+rim));
        }
        pixels[idx+3]=Math.round((alpha+rim)*255);
      }
    }
  }
  return PNG.sync.write(image);
}

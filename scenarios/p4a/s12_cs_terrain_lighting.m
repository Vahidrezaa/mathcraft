%% s12 — Computer Science / Graphics: procedural terrain + lighting comparison
% A CS student in a graphics course generates fractal terrain with
% diamond–square, then demonstrates how lighting and shading models
% change the perceived quality of the SAME heightfield.
clear; close all; clc;

% Diamond–square fractal terrain 129x129
n = 129;
rng(3);
H = zeros(n);
H(1,1)=0.5; H(1,n)=0.4; H(n,1)=0.6; H(n,n)=0.45;
step = n - 1; rough = 0.55;
while step > 1
    half = step/2;
    % diamond — centers at (half+1, half+1) + step*k (reference algorithm)
    for i = half+1:step:n-half
        for j = half+1:step:n-half
            m = (H(i-half,j-half) + H(i+half,j-half) + H(i-half,j+half) + H(i+half,j+half))/4;
            H(i, j) = m + rough*step/n*randn;
        end
    end
    % square
    for i = 1:step:n
        for j = 1:step:n
            offs = [half 0; 0 half; -half 0; 0 -half];
            for o = 1:size(offs,1)
                di = offs(o,1); dj = offs(o,2);
                r = i + di; c = j + dj;
                if r >= 1 && r <= n && c >= 1 && c <= n && H(r, c) == 0
                    s = 0; cnt = 0;
                    if r-half >= 1,  s = s + H(r-half, c); cnt = cnt + 1; end
                    if r+half <= n,  s = s + H(r+half, c); cnt = cnt + 1; end
                    if c-half >= 1,  s = s + H(r, c-half); cnt = cnt + 1; end
                    if c+half <= n,  s = s + H(r, c+half); cnt = cnt + 1; end
                    H(r, c) = s/cnt + rough*step/n*randn;
                end
            end
        end
    end
    step = half;
end
H = (H - min(H(:)))/(max(H(:)) - min(H(:)));

[X, Y] = meshgrid(1:n, 1:n);
fprintf('terrain: %dx%d, relief = %.2f\n', n, n, max(H(:)));

% Same data under four presentation modes (the point of the exercise)
figure('Name','Shading comparison');
subplot(2,2,1);
surf(X, Y, H); shading flat; colormap(jet);
title('shading flat');
subplot(2,2,2);
surf(X, Y, H); shading interp; colormap(jet);
title('shading interp');
subplot(2,2,3);
mesh(X, Y, H);
title('mesh wireframe');
subplot(2,2,4);
contourf(X, Y, H, 15); colormap(jet);
title('contour map');

% Light-source experiments: camlight + phong-like look via material
figure('Name','Lit terrain');
surf(X, Y, H, 'EdgeColor','none');
xlabel('x'); ylabel('y'); zlabel('height');
title('Fractal terrain with lighting');
colormap(gray);
colorbar;
view(145, 50);

% Water level cut (flood fill visual): show only below-water contours
figure('Name','Sea level');
contourf(X, Y, H < 0.35);
xlabel('x'); ylabel('y');
title('Land below sea level (binary fill)');
axis equal;

fprintf('done — 3 figures expected\n');

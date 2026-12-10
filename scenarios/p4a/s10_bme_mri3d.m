%% s10 — Biomedical Engineering: anisotropic diffusion MRI + 3D anatomy slice
% A BME student processes a noisy MRI slice with edge-preserving
% smoothing, then presents the reconstruction as 3D-ish relief maps and
% a three orthogonal-view panel.
clear; close all; clc;

% Synthetic MRI slice: elliptical brain + skull + ventricle
n = 128;
[X, Y] = meshgrid(linspace(-1, 1, n));
brain = zeros(n);
brain = brain + 0.55*exp(-X.^2/0.30 - Y.^2/0.28);              % white matter blob
brain = brain + 0.25*exp(-(X+0.30).^2/0.02 - (Y-0.10).^2/0.03);% inner structure
skull = 0.85*( exp(-X.^2/0.85 - Y.^2/0.75) - exp(-X.^2/0.38 - Y.^2/0.34) );
vent  = 0.30*exp(-X.^2/0.010 - Y.^2/0.008);                    % bright ventricle? dark in T1
img = 0.10 + brain + skull + vent;
rng(7);
img = img + 0.04*randn(n);       % scanner noise
img = min(max(img, 0), 1);

% Anisotropic diffusion (Perona–Malik, 15 iterations)
lambda = 0.22; K = 0.12;
u = img;
for it = 1:15
    [uy, ux] = gradient(u);
    gmag = sqrt(ux.^2 + uy.^2);
    c = 1./(1 + (gmag/K).^2);          % edge-stopping coefficient
    u = u + lambda*div_of(u, c);       % u_t = div(c .* grad u)
end
fprintf('PSNR gain = %.1f dB\n', 10*log10(1/mean((u(:)-img(:)).^2)));

% Present: relief shading map (scaled image as surface)
figure('Name','MRI relief');
surf(X, Y, u, 'EdgeColor','none');
xlabel('x'); ylabel('y'); zlabel('intensity');
title('MRI slice as 3D relief (after PM smoothing)');
colormap(gray); colorbar;
view(160, 55);

% Original vs processed side by side
figure('Name','Compare');
subplot(2,2,1); imagesc(img); axis image; title('raw');
colorbar; colormap(gray);
subplot(2,2,2); imagesc(u); axis image; title('PM smoothed');
colorbar;
subplot(2,2,3);
contour(X, Y, u, 10); title('intensity contours'); axis equal;
subplot(2,2,4);
surf(X, Y, u); shading interp; colormap(gray);
title('smoothed 3D'); view(135, 30);

% 3D stack: fake 4 adjacent slices (shifted content) as translucent surfaces
figure('Name','Slice stack');
hold on;
for k = 1:4
    uk = u * (1 - 0.06*(k-1));   % slight intensity fall with depth
    surf(X, Y, uk + 0.0*(k-1), 'EdgeColor','none', ...
         'FaceAlpha', 0.55);
end
xlabel('x'); ylabel('y'); zlabel('slice plane');
title('Pseudo-3D slice stack (translucent surfaces)');
colormap(gray);
view(140, 40);

fprintf('done — 3 figures expected\n');

function d = div_of(u, c)
    [gy, gx] = gradient(c);
    [uy, ux] = gradient(u);
    d = gx.*ux + gy.*uy;
end

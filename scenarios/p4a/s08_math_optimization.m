%% s08 — Mathematics / Numerical Methods: 3D optimization landscape + gradient field
% A math student visualizes the Himmelblau optimization benchmark and
% its gradient field to explain why optimizers get stuck in different basins.
clear; close all; clc;

f = @(x,y) (x.^2 + y - 11).^2 + (x + y.^2 - 7).^2;
[X, Y] = meshgrid(-6:0.08:6);
Z = f(X, Y);
Zlog = log10(Z + 1e-2);     % log scale to see basins

figure('Name','Himmelblau surface');
surf(X, Y, Zlog, 'EdgeColor','none');
xlabel('x'); ylabel('y'); zlabel('log_{10} f');
title('Himmelblau function (log scale)');
colormap(jet); colorbar;
view(135, 45);

figure('Name','Contour map');
contourf(X, Y, Zlog, 25);
hold on;
% Known four minima — mark them
mx = [3; -2.805118; -3.779310; 3.584428];
my = [2; 3.131312; -3.283186; -1.848126];
plot(mx, my, 'w+', 'MarkerSize', 12, 'LineWidth', 2);
xlabel('x'); ylabel('y');
title('Log-contours + four global minima');
colorbar; colormap(jet);
axis equal tight;

% Gradient magnitude surface
[GX, GY] = gradient(Z, 0.08, 0.08);   % [dF/dx, dF/dy] — MATLAB order
Gmag = sqrt(GX.^2 + GY.^2);
figure('Name','Gradient magnitude');
surf(X, Y, log10(Gmag + 1e-6), 'EdgeColor','none');
xlabel('x'); ylabel('y'); zlabel('|grad| (log)');
title('Gradient magnitude — flat near minima');
colormap(parula); colorbar;

% Descent direction field (coarse grid, arrows as plot segments)
figure('Name','Descent field');
k = 1:6:size(X,1);
[Xs, Ys] = meshgrid(X(1, k), Y(k, 1));   % coarse 26x26 grid from axis vectors
Gs = sqrt(GX(k,k).^2 + GY(k,k).^2) + 1e-9;
Gxn = -GX(k,k)./Gs; Gyn = -GY(k,k)./Gs;    % negative = descent
h = 0.25;
contour(X, Y, Zlog, 12);
hold on;
for i = 1:numel(Xs)
    plot([Xs(i) Xs(i)+h*Gxn(i)], [Ys(i) Ys(i)+h*Gyn(i)], 'k-');
end
xlabel('x'); ylabel('y');
title('Descent direction field (coarse grid)');
axis equal;

fprintf('f(minima) checks: %.2f\n', f(3, 2));
fprintf('done — 4 figures expected\n');

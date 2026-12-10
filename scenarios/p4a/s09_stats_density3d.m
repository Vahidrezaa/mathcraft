%% s09 — Statistics / Data Science: 3D histogram + bivariate density
% A stats student with survey data builds a 3D histogram (bar3-style
% via surf of counts), a bivariate normal kernel density, and a
% regression surface with residual drop-lines.
clear; close all; clc;

% Synthetic but realistic exam data: hours studied vs score
rng(42);
hours  = 2 + 8*rand(400, 1);
score  = 30 + 7*hours + 15*randn(400, 1);
score  = min(max(score, 0), 100);

% 3D histogram: bin the joint data (bar3 replacement via bincount)
xb = 0:2:12;  yb = 0:10:100;
H = zeros(numel(xb)-1, numel(yb)-1);
for i = 1:numel(hours)
    xi = find(hours(i) >= xb(1:end-1) & hours(i) < xb(2:end), 1);
    yi = find(score(i) >= yb(1:end-1) & score(i) < yb(2:end), 1);
    if ~isempty(xi) && ~isempty(yi)
        H(xi, yi) = H(xi, yi) + 1;
    end
end

[XC, YC] = meshgrid(xb(1:end-1)+1, yb(1:end-1)+5);   % XC: hours-axis rows? no —
% meshgrid(x,y) returns XC (ny x nx) with x along COLUMNS. H is (nxb x nyb),
% so transpose the grids to match MATLAB surf(X,Y,Z) column-major layout:
figure('Name','3D histogram (surf)');
surf(XC, YC, H', 'EdgeColor','interp');
xlabel('hours'); ylabel('score'); zlabel('count');
title('Joint frequency surface');
colormap(parula); colorbar;
view(125, 35);

% Bivariate normal KDE on a grid (product of univariate Gaussians, coarse)
xg = 0:0.5:12; yg = 0:2:100;
D = zeros(numel(xg), numel(yg));
hx = 0.8; hy = 6;   % bandwidths
for i = 1:numel(xg)
    for j = 1:numel(yg)
        D(i,j) = mean( normpdf((xg(i)-hours)/hx) .* normpdf((yg(j)-score)/hy) );
    end
end
D = D / sum(D(:));
[XG, YG] = meshgrid(xg, yg);
figure('Name','KDE surface');
surf(XG, YG, D', 'EdgeColor','none');
xlabel('hours'); ylabel('score'); zlabel('density');
title('Bivariate kernel density estimate');
colormap(hot); colorbar;

% Linear regression surface + residual drop lines
p = polyfit(hours, score, 1);
xf = linspace(0, 12, 30);
yfit = p(1)*xf + p(2);
[XF, YF] = meshgrid(xf, yfit);
Zsurf = p(1)*XF + p(2) + 0*YF;   % plane
figure('Name','Regression plane');
surf(XF, YF, Zsurf, 'EdgeColor','none'); hold on;
% residual drop lines from data (sampled) to the plane
for i = 1:20:length(hours)
    zi = p(1)*hours(i) + p(2);
    plot3([hours(i) hours(i)], [score(i) score(i)], [zi score(i)], 'r-');
end
xlabel('hours'); ylabel('score (as y)'); zlabel('plane z');
title('Regression plane with residual drops');
grid on;

fprintf('slope = %.2f, R = %.3f\n', p(1), corr(hours, score));
fprintf('done — 3 figures expected\n');

function y = normpdf(x)
    y = exp(-x.^2/2)/sqrt(2*pi);
end

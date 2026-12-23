function [r, err] = ricemath_beams_uncertain(name, varargin)
    % RICEMATH_BEAMS_UNCERTAIN  Independent scalar measured inputs via the C ABI.
    %   Copyright (c) 2026 Kevin J. Rice
    values = [];
    deviations = [];
    use_single = false;
    kind = 0;
    if any(strcmp(name, {'reactions', 'at', 'extremes'}))
        beam = varargin{1};
        kind = beam(1);
        counts = [3 2 4 2 3 3 3 2 2 4 2 3 2 3 2 3 3];
        values = double(beam(2:counts(kind + 1) + 1));
        deviations = zeros(size(values));
        varargin = varargin(2:end);
    end
    for k = 1:numel(varargin)
        [value, deviation] = measured_parts(varargin{k});
        use_single = use_single || isa(value, 'single') || isa(deviation, 'single');
        values(end + 1) = double(value);
        deviations(end + 1) = double(deviation);
    end
    [r, err] = ricemath_beams_mex('__uncertain', name, double(kind), ...
                                  values, deviations, double(use_single));
    if isempty(err)
        % Decode the C notes, preserving corner and input limit warnings.
        names = {'span', 'section', 'load_x', 'e', 'i'};
        if numel(values) == 2
            names = {'span', 'load_x'};
        end
        for note = r.notes
            if mod(note, 256) == 1
                index = min(max(1, floor(note / 256)), numel(names));
                warning('ricemath:beams:near_limit', 'near_limit: %s', names{index});
            end
        end
        r = rmfield(r, 'notes');
    end
end

function [value, deviation] = measured_parts(x)
    % Validate one independent scalar measured input.
    if isstruct(x)
        if ~isscalar(x) || ~isfield(x, 'value') || ~isfield(x, 'std_dev')
            error('ricemath:beams:argument', 'expected scalar struct with value and std_dev');
        end
        value = x.value;
        deviation = x.std_dev;
    else
        value = x;
        deviation = 0;
    end
    if ~isnumeric(value) || ~isreal(value) || ~isscalar(value)
        error('ricemath:beams:argument', 'value must be a real scalar number');
    end
    if ~isnumeric(deviation) || ~isreal(deviation) || ~isscalar(deviation) || ...
            ~isfinite(deviation) || deviation < 0
        error('ricemath:beams:argument', 'std_dev must be finite and nonnegative');
    end
end

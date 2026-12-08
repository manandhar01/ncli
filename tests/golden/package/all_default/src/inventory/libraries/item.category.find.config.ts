import {
    FindConfigOptionsDto,
    OwnershipScope,
} from '@lumivyatechnology/nest-core';
import { ItemCategoryEntity } from '../entities/item.category.entity';

export const itemCategoryFindConfig = (
    scope: OwnershipScope,
): FindConfigOptionsDto<ItemCategoryEntity> => ({
    searchableColumns: [],
    orderBy: 'created_at',
    orderDirection: 'DESC',
    columns: [],
    where: scope.where,
});
